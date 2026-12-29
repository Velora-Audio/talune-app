//! Testes do modo loop (`Clip::open_loop`): a capa animada relê a mesma
//! fixture H.264+AAC de 3 s (`fixtures/clip-640.mp4`) volta após volta,
//! sem áudio, sem `Ended` e sem crescer na RAM.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use talune_clip::Clip;

/// Os testes deste binário medem o RSS do processo: rodam um de cada vez.
static VEZ: Mutex<()> = Mutex::new(());

/// Caminho da fixture gerada com ffmpeg (H.264 640x360 + AAC, 3 s).
fn fixture() -> String {
    format!("{}/tests/fixtures/clip-640.mp4", env!("CARGO_MANIFEST_DIR"))
}

/// Contabilidade justa do RSS para o teste: poda agressiva (devolve as
/// páginas livres a cada `free`, sem acumular retenção) e mapa direto a
/// partir de 32 KiB (bloco solto é desmapeado na hora). Só vale neste
/// processo de teste; a produção não muda. Sem isso, o RSS direto varia
/// ±5 MiB com a loteria do alocador entre execuções idênticas.
// SAFETY: só ajusta parâmetros do alocador; válido em qualquer altura.
#[cfg(target_os = "linux")]
fn contabilidade_justa() {
    unsafe {
        libc::mallopt(libc::M_TRIM_THRESHOLD, 32 * 1024);
        libc::mallopt(libc::M_MMAP_THRESHOLD, 32 * 1024);
    }
}

/// Amostra o RSS drenado e quieto: pausa, esvazia as filas, espera os
/// quadros em voo pousarem, esvazia de novo, poda e lê; depois retoma o
/// loop. Com a poda agressiva, o que resta é o conjunto vivo parado — o
/// mesmo a cada volta, a menos que o loop acumule.
fn amostra_rss_kib(clip: &mut Clip) -> u64 {
    clip.pause();
    while clip.poll_frame().is_some() {}
    while clip.poll_event().is_some() {}
    std::thread::sleep(Duration::from_millis(200));
    while clip.poll_frame().is_some() {}
    while clip.poll_event().is_some() {}
    // SAFETY: só devolve páginas livres; não invalida nada alocado.
    #[cfg(target_os = "linux")]
    unsafe {
        libc::malloc_trim(0);
    }
    let rss = vmrss_kib();
    clip.play();
    rss
}

/// A RAM residente do processo em KiB (`VmRSS` do `/proc/self/status`;
/// 0 fora do Linux, onde o teste de memória não roda).
fn vmrss_kib() -> u64 {
    #[cfg(target_os = "linux")]
    {
        let status = std::fs::read_to_string("/proc/self/status").expect("lê o status do processo");
        let linha = status
            .lines()
            .find(|l| l.starts_with("VmRSS:"))
            .expect("status traz o VmRSS");
        linha
            .split_whitespace()
            .nth(1)
            .and_then(|kb| kb.parse::<u64>().ok())
            .expect("VmRSS em kB")
    }
    #[cfg(not(target_os = "linux"))]
    {
        0
    }
}

/// Voltas de aquecimento antes da janela medida. Zero: a amostragem
/// podada enxerga o conjunto vivo, que não tem rampa (a rampa do RSS
/// direto é retenção do alocador — 50 seeks sem playback achatam
/// sozinhos, +168 KiB nos últimos 20).
const AQUECIMENTO: u32 = 0;

/// Toca `AQUECIMENTO` voltas de aquecimento mais `medidas` voltas naturais
/// (a fixture tem 3 s), medindo o RSS no fim da 2ª e da última volta da
/// janela; devolve `(rss_segunda_kb, rss_ultima_kb)`. Cada volta precisa
/// entregar ao menos um quadro novo — loop parado também não vaza.
fn toca_voltas(clip: &mut Clip, medidas: u32) -> (u64, u64) {
    assert!(medidas >= 2, "ao menos duas voltas medidas");
    let mut feitas = 0u32;
    let mut maior_pos = Duration::ZERO;
    let mut quadros_na_volta = 0u32;
    let mut rss_segunda = None;
    let inicio = Instant::now();
    loop {
        while clip.poll_frame().is_some() {
            quadros_na_volta += 1;
        }
        // O loop nunca emite `Ended`: o fim vira recomeço por dentro.
        assert!(
            !matches!(clip.poll_event(), Some(talune_clip::ClipEvent::Ended)),
            "o loop emitiu Ended na volta {feitas}"
        );
        let pos = clip.position();
        if pos + Duration::from_secs(1) < maior_pos {
            assert!(
                quadros_na_volta > 0,
                "a volta {feitas} não entregou nenhum quadro"
            );
            feitas += 1;
            quadros_na_volta = 0;
            maior_pos = pos;
            let medidas_feitas = feitas.saturating_sub(AQUECIMENTO);
            eprintln!(
                "volta {feitas} (medida {medidas_feitas}): {} KiB",
                vmrss_kib()
            );
            if medidas_feitas == 2 {
                rss_segunda = Some(amostra_rss_kib(clip));
            }
            if medidas_feitas == medidas {
                // Três ou mais medidas: a 2ª sempre foi amostrada antes.
                return (
                    rss_segunda.expect("duas voltas medidas"),
                    amostra_rss_kib(clip),
                );
            }
        } else {
            maior_pos = maior_pos.max(pos);
        }
        assert!(
            inicio.elapsed() < Duration::from_secs(180),
            "só {feitas} voltas em 180 s"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn loop_recomeca_sem_ended() {
    let _vez = VEZ.lock().expect("vez do teste de loop");
    let mut clip = Clip::open_loop(&fixture()).expect("abre a fixture em loop");
    // Mudo de verdade: sem trilha ativa e sem erro de saída.
    assert!(!clip.has_audio(), "o loop ignora o áudio");
    assert_eq!(clip.audio_error(), None);
    let (antes, depois) = toca_voltas(&mut clip, 2);
    let _ = (antes, depois);
}

#[test]
#[cfg(target_os = "linux")]
fn loop_nao_vaza_ram() {
    let _vez = VEZ.lock().expect("vez do teste de loop");
    #[cfg(target_os = "linux")]
    contabilidade_justa();
    let mut clip = Clip::open_loop(&fixture()).expect("abre a fixture em loop");
    eprintln!("motor do loop: {:?}", clip.video_backend());
    // Quatro voltas (o piso são três): a 1ª absorve o aquecimento do
    // descodificador, a conta vale entre a 2ª e a última.
    let (segunda, ultima) = toca_voltas(&mut clip, 4);
    let deriva = segunda.abs_diff(ultima);
    eprintln!("RSS 2ª={segunda} KiB última={ultima} KiB deriva={deriva} KiB");
    assert!(
        deriva <= 5 * 1024,
        "RSS derivou {deriva} KiB entre a 2ª ({segunda}) e a última ({ultima}) volta"
    );
}
