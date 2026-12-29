//! Testes do spike sobre mídia real: H.264+AAC de 3 s (`fixtures/clip-640.mp4`).
//!
//! A fixture foi gerada com ffmpeg (189 KB; o teto do spike é 200 KB):
//! `ffmpeg -f lavfi -i testsrc2=size=640x360:rate=30:duration=3`
//! `-f lavfi -i sine=frequency=440:duration=3` `-c:v libx264 -preset veryfast`
//! `-crf 28 -pix_fmt yuv420p -c:a aac -b:a 64k -shortest clip-640.mp4`.
use std::time::{Duration, Instant};

use talune_clip::{Clip, ClipEvent};

/// Caminho da fixture gerada com ffmpeg (H.264 640x360 + AAC, 3 s).
fn fixture() -> String {
    format!("{}/tests/fixtures/clip-640.mp4", env!("CARGO_MANIFEST_DIR"))
}

/// Gira `f` até voltar `Some` ou estourar o prazo; devolve o valor ou entra em pânico.
fn aguarda<T>(prazo: Duration, o_que: &str, mut f: impl FnMut() -> Option<T>) -> T {
    let inicio = Instant::now();
    loop {
        if let Some(v) = f() {
            return v;
        }
        assert!(
            inicio.elapsed() < prazo,
            "tempo esgotado aguardando {o_que} após {:?}",
            inicio.elapsed()
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn abre_e_entrega_quadros_bgra() {
    let mut clip = Clip::open(&fixture()).expect("abre a fixture");
    assert_eq!(clip.duration(), Some(Duration::from_secs(3)));
    clip.play();
    let mut quadros = 0u32;
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_secs(10) && quadros < 5 {
        if let Some(q) = clip.poll_frame() {
            assert_eq!((q.width, q.height), (640, 360), "tamanho da fixture");
            assert_eq!(
                q.bgra.len(),
                640 * 360 * 4,
                "BGRA justo: 4 bytes por pixel, sem passada"
            );
            quadros += 1;
        } else {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    assert!(quadros >= 5, "entregou poucos quadros novos: {quadros}");
}

#[test]
fn seek_chega_perto_do_alvo() {
    let mut clip = Clip::open(&fixture()).expect("abre a fixture");
    let alvo = Duration::from_millis(2000);
    clip.seek(alvo);
    clip.play();
    let quadro = aguarda(Duration::from_secs(10), "quadro pós-seek", || {
        clip.poll_frame()
            .filter(|q| q.pts.abs_diff(alvo) <= Duration::from_millis(300))
    });
    assert!(
        quadro.pts.abs_diff(alvo) <= Duration::from_millis(300),
        "quadro a {:?} do alvo de 2 s",
        quadro.pts.abs_diff(alvo)
    );
}

#[test]
fn fim_emite_ended() {
    let mut clip = Clip::open(&fixture()).expect("abre a fixture");
    clip.seek(Duration::from_millis(2800));
    clip.play();
    aguarda(Duration::from_secs(10), "evento Ended", || {
        while clip.poll_frame().is_some() {}
        match clip.poll_event()? {
            ClipEvent::Ended => Some(()),
            ClipEvent::Error(e) => panic!("erro inesperado antes do fim: {e}"),
        }
    });
}

#[test]
fn arquivo_inexistente_da_erro() {
    let erro = Clip::open("/caminho/que/nao/existe-talune.mp4").expect_err("abre??");
    let msg = erro.to_string();
    assert!(!msg.is_empty(), "o erro carrega um diagnóstico");
}

#[test]
fn audio_decodificado_chega_na_saida() {
    let (saida, stats) = audio_out::fake::FakeOutput::shared();
    let mut clip = Clip::open_com_saida(&fixture(), saida).expect("abre a fixture");
    clip.play();
    aguarda(Duration::from_secs(10), "PCM na saída", || {
        while clip.poll_frame().is_some() {}
        (stats.played_frames() > 480).then_some(())
    });
    let formatos = stats.starts();
    assert_eq!(formatos.len(), 1, "um start com o formato do PCM");
    assert_eq!(formatos[0].sample_rate, 48_000);
    assert_eq!(formatos[0].channels, 2);
    assert_eq!(formatos[0].format, audio_out::PcmFormat::S16Le);
    assert!(
        stats.played_frames() > 480,
        "mais de um bloco de 10 ms chegou: {}",
        stats.played_frames()
    );
}
