//! Toca um arquivo de ponta a ponta e imprime, a cada segundo: fps
//! mostrado, RAM do processo (VmRSS) e quadros descartados. O orquestrador
//! usa no clipe real para o gate do spike (pico de RAM, estabilidade).
//!
//! Uso: `cargo run -p talune-clip --example bench -- <arquivo> [segundos]`
//!
//! Sem saída de áudio: a bomba interna puxa e descarta o PCM (é o que move
//! o relógio), então o bench roda até sem placa de som.

use std::time::{Duration, Instant};

use talune_clip::{Clip, ClipEvent};

/// RAM residente do processo em MiB, lida do `/proc` (Linux do gate).
#[cfg(target_os = "linux")]
fn rss_mib() -> Option<f64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let linha = status.lines().find(|l| l.starts_with("VmRSS:"))?;
    let kb: f64 = linha.split_whitespace().nth(1)?.parse().ok()?;
    Some(kb / 1024.0)
}

#[cfg(not(target_os = "linux"))]
fn rss_mib() -> Option<f64> {
    None
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(arquivo) = args.first() else {
        eprintln!("uso: bench <arquivo> [segundos]");
        std::process::exit(2);
    };
    let limite: Option<Duration> = args
        .get(1)
        .and_then(|s| s.parse::<u64>().ok())
        .map(Duration::from_secs);

    let mut clip = Clip::open(arquivo).unwrap_or_else(|e| {
        eprintln!("falha ao abrir {arquivo}: {e}");
        std::process::exit(1);
    });
    println!(
        "aberto: duração {:?}, backend {:?}",
        clip.duration(),
        clip.video_backend().unwrap_or("-")
    );
    clip.play();

    let inicio = Instant::now();
    let mut janela = Instant::now();
    let mut mostrados = 0u64;
    let mut segundos = 0u64;
    let mut pico_rss = 0.0f64;
    loop {
        if limite.is_some_and(|l| inicio.elapsed() >= l) {
            break;
        }
        let mut acabou = false;
        while let Some(ev) = clip.poll_event() {
            match ev {
                ClipEvent::Ended => acabou = true,
                ClipEvent::Error(e) => {
                    eprintln!("erro no clipe: {e}");
                    std::process::exit(1);
                }
            }
        }
        if acabou {
            break;
        }
        while clip.poll_frame().is_some() {
            mostrados += 1;
        }
        if janela.elapsed() >= Duration::from_secs(1) {
            segundos += 1;
            let dt = janela.elapsed().as_secs_f64();
            janela = Instant::now();
            let rss = rss_mib().unwrap_or(f64::NAN);
            pico_rss = pico_rss.max(rss);
            println!(
                "t={segundos}s fps={:.1} rss={rss:.1}MiB descartados={}",
                mostrados as f64 / dt,
                clip.dropped_frames(),
            );
            mostrados = 0;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    println!(
        "fim: {segundos}s tocados em {:.1}s, pico de RSS {pico_rss:.1}MiB, descartados no total {}",
        inicio.elapsed().as_secs_f64(),
        clip.dropped_frames(),
    );
}
