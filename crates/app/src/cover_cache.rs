//! O cache em disco dos mp4 das capas animadas (`videoCover`).
//!
//! Guarda os BYTES do mp4 (não os quadros: 1280p/10 s cabem em poucos MB)
//! em `cache/video-covers/` (ver `VIDEO_COVER_CACHE_DIR` em
//! `talune_platform::paths`), com a chave `uuid+tamanho` — 1280 e 320 do
//! mesmo clipe são arquivos distintos. A leitura é read-through
//! ([`obter`]): acerto volta do disco sem rede; erro volta a baixar e
//! guarda. A evicção é LRU por mtime ([`evictar`]) enquanto passar do
//! teto; teto `None` (sem limite) nunca evicta. O decode continua em
//! streaming a partir dos bytes ([`CoverStream::from_bytes`]).
//!
//! Porte do `image_cache.rs` do TidalGPUI (mesmo autor): mesma disciplina
//! (acerto encosta no arquivo, gravação poupa o recém-gravado), só para
//! os mp4 — sem repartir orçamento com as fixas.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// A extensão dos arquivos guardados (só entra mp4).
const EXTENSAO: &str = "mp4";

/// As opções de teto que os Ajustes oferecem, em GB.
pub const LIMITE_OPCOES_GB: [f64; 4] = [0.25, 0.5, 1.0, 2.0];

/// O índice em [`LIMITE_OPCOES_GB`] mais próximo de `gb` (fora da faixa,
/// a ponta mais próxima).
pub fn indice_do_limite(gb: f64) -> usize {
    let mut melhor = 0;
    for (i, &opcao) in LIMITE_OPCOES_GB.iter().enumerate() {
        if (opcao - gb).abs() < (LIMITE_OPCOES_GB[melhor] - gb).abs() {
            melhor = i;
        }
    }
    melhor
}

/// Os pontos finitos do slider do teto (os mesmos valores de
/// [`LIMITE_OPCOES_GB`); o último ponto do slider é o sem-limite.
pub const LIMITES_GB: [f64; 4] = LIMITE_OPCOES_GB;

/// O passo do slider do teto a partir das settings: 0..=3 nos pontos
/// finitos, 4 no sem-limite (o último ponto).
pub fn passo_do_slider(max_gb: f64, unlimited: bool) -> usize {
    if unlimited {
        LIMITES_GB.len()
    } else {
        indice_do_limite(max_gb)
    }
}

/// Aplica o passo do slider: o passo 4 liga o sem-limite e devolve o
/// `ultimo_gb` intacto (a volta restaura o limite); 0..=3 desliga o
/// sem-limite e devolve o ponto finito correspondente.
pub fn aplicar_passo(passo: usize, ultimo_gb: f64) -> (f64, bool) {
    if passo >= LIMITES_GB.len() {
        (ultimo_gb, true)
    } else {
        (LIMITES_GB[passo], false)
    }
}

/// O teto em bytes a partir das settings: `None` é sem limite (nunca
/// evicta) — vale com `unlimited` ligado ou `max_gb <= 0`.
pub fn max_bytes_das_settings(max_gb: f64, unlimited: bool) -> Option<u64> {
    if unlimited || !max_gb.is_finite() || max_gb <= 0.0 {
        return None;
    }
    Some((max_gb * 1024.0 * 1024.0 * 1024.0) as u64)
}

/// O teto dos mp4: 2/3 do orçamento único (`None` = sem limite, nunca
/// evicta). Somado ao 1/3 das fixas, fecha o teto das settings.
///
/// A ordem de quem cai vem do índice SQL (`cover_cache`, espécie
/// `video`, `ORDER BY accessed_ms`): o SQL apaga as linhas, o app
/// apaga os arquivos (ver `refresh_cover_loop` na shell).
pub fn orcamento_video(teto: Option<u64>) -> Option<u64> {
    teto.map(|t| t - t / 3)
}

/// A chave do arquivo para `url` no tamanho servido `size`: o uuid da
/// URL mais o tamanho — 1280 ≠ 320. Só saem ASCII de arquivo.
pub fn chave(url: &str, size: u32) -> String {
    let sem_query = url.split(['?', '#']).next().unwrap_or(url);
    // O segmento final "{largura}x{altura}.mp4" sai: o `size` manda, e a
    // mesma URL canônica serve a todos os tamanhos pedidos.
    let sem_tamanho = match sem_query.rsplit_once('/') {
        Some((base, cauda)) if eh_tamanho_mp4(cauda) => base,
        _ => sem_query,
    };
    let apos_host = sem_tamanho.split("://").nth(1).unwrap_or(sem_tamanho);
    let mut partes: Vec<&str> = apos_host
        .split('/')
        .filter(|parte| !parte.is_empty())
        .collect();
    if partes.len() > 1 {
        partes.remove(0); // o host fora
    }
    if partes.first() == Some(&"videos") {
        partes.remove(0);
    }
    let base: String = partes
        .join("-")
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let base = if base.is_empty() {
        "capa".to_string()
    } else {
        base
    };
    format!("{base}-{size}.{EXTENSAO}")
}

/// Se `cauda` é um segmento "{largura}x{altura}.mp4".
fn eh_tamanho_mp4(cauda: &str) -> bool {
    let Some(base) = cauda.strip_suffix(".mp4") else {
        return false;
    };
    let Some((largura, altura)) = base.split_once('x') else {
        return false;
    };
    !largura.is_empty()
        && !altura.is_empty()
        && largura.bytes().all(|b| b.is_ascii_digit())
        && altura.bytes().all(|b| b.is_ascii_digit())
}

/// O caminho do `url`/`size` dentro de `cache_dir`.
pub fn caminho_para(url: &str, size: u32, cache_dir: &Path) -> PathBuf {
    cache_dir.join(chave(url, size))
}

/// Lê do disco e encosta no mtime (o acerto conta no LRU). `None` em
/// qualquer falha — quem chama baixa de novo.
pub fn ler(url: &str, size: u32, cache_dir: &Path) -> Option<Vec<u8>> {
    let caminho = caminho_para(url, size, cache_dir);
    let bytes = fs::read(&caminho).ok()?;
    encostar(&caminho);
    Some(bytes)
}

/// Guarda `bytes` e evicta o excedente (`None` = sem limite, nunca
/// evicta). Erro de disco não derruba quem chama.
pub fn guardar(
    url: &str,
    size: u32,
    cache_dir: &Path,
    max_bytes: Option<u64>,
    bytes: &[u8],
) -> io::Result<()> {
    let caminho = caminho_para(url, size, cache_dir);
    if let Some(pai) = caminho.parent() {
        fs::create_dir_all(pai)?;
    }
    // Temporário + rename: nunca deixa meio arquivo no cache.
    let tmp = caminho.with_extension("tmp");
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, &caminho)?;
    if let Some(teto) = max_bytes {
        evictar(cache_dir, teto, Some(&caminho));
    }
    Ok(())
}

/// Read-through: disco primeiro, `baixar` só no miss (o miss guarda o
/// que voltar). `None` quando nem o disco nem a rede têm o clipe.
pub fn obter(
    url: &str,
    size: u32,
    cache_dir: &Path,
    max_bytes: Option<u64>,
    baixar: impl FnOnce() -> Option<Vec<u8>>,
) -> Option<Vec<u8>> {
    if let Some(bytes) = ler(url, size, cache_dir) {
        return Some(bytes);
    }
    let bytes = baixar()?;
    if bytes.is_empty() {
        return None;
    }
    let _ = guardar(url, size, cache_dir, max_bytes, &bytes);
    Some(bytes)
}

/// Expulsa os mais velhos (por mtime) até caber em `max_bytes`; poupa
/// `poupar` (o recém-gravado) no empate de relógio.
pub fn evictar(cache_dir: &Path, max_bytes: u64, poupar: Option<&Path>) {
    let mut arquivos = listados(cache_dir);
    let mut total: u64 = arquivos.iter().map(|(_, tamanho, _)| tamanho).sum();
    if total <= max_bytes {
        return;
    }
    // Os mais velhos primeiro; sem mtime, cai primeiro.
    arquivos.sort_by_key(|(_, _, mtime)| *mtime);
    for (caminho, tamanho, _) in arquivos {
        if total <= max_bytes {
            break;
        }
        if poupar.is_some_and(|p| p == caminho.as_path()) {
            continue;
        }
        if fs::remove_file(&caminho).is_ok() {
            total = total.saturating_sub(tamanho);
        }
    }
}

/// Apaga os clipes guardados (o botão "Excluir tudo"); o dir continua.
pub fn purge(cache_dir: &Path) -> io::Result<()> {
    let entradas = match fs::read_dir(cache_dir) {
        Ok(entradas) => entradas,
        Err(erro) if erro.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(erro) => return Err(erro),
    };
    for entrada in entradas {
        let entrada = entrada?;
        let caminho = entrada.path();
        if entrada.file_type()?.is_file() {
            fs::remove_file(&caminho)?;
        }
    }
    Ok(())
}

/// Os bytes ocupados agora (dir ausente: 0).
pub fn tamanho_atual(cache_dir: &Path) -> u64 {
    listados(cache_dir)
        .iter()
        .map(|(_, tamanho, _)| tamanho)
        .sum()
}

/// O tamanho para os Ajustes ("5.0 MB", "1.50 GB", "0 B").
pub fn tamanho_legivel(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let bytes = bytes as f64;
    if bytes < KB {
        format!("{} B", bytes as u64)
    } else if bytes < MB {
        format!("{:.1} KB", bytes / KB)
    } else if bytes < GB {
        format!("{:.1} MB", bytes / MB)
    } else {
        format!("{:.2} GB", bytes / GB)
    }
}

/// Os arquivos do dir com tamanho e mtime (sem mtime: época zero, que
/// cai primeiro na evicção).
fn listados(cache_dir: &Path) -> Vec<(PathBuf, u64, SystemTime)> {
    let Ok(entradas) = fs::read_dir(cache_dir) else {
        return Vec::new();
    };
    let mut arquivos = Vec::new();
    for entrada in entradas.flatten() {
        let caminho = entrada.path();
        let Ok(meta) = entrada.metadata() else {
            continue;
        };
        if !meta.is_file() {
            continue;
        }
        let mtime = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
        arquivos.push((caminho, meta.len(), mtime));
    }
    arquivos
}

/// Encosta no mtime do arquivo (o acerto do LRU): no Unix via
/// `utimensat` com tempo nulo (agora); fora dele, nada — a ordem cai
/// para a de gravação.
fn encostar(caminho: &Path) {
    #[cfg(unix)]
    {
        use std::ffi::CString;
        use std::os::unix::ffi::OsStrExt;
        let Ok(fio) = CString::new(caminho.as_os_str().as_bytes()) else {
            return;
        };
        // SAFETY: `fio` é um NUL-terminado válido e tempos nulo pede
        // UTIME_NOW ao núcleo; sem saída que precise ler.
        unsafe {
            libc::utimensat(libc::AT_FDCWD, fio.as_ptr(), std::ptr::null(), 0);
        }
    }
    #[cfg(not(unix))]
    let _ = caminho;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chave_inclui_o_size() {
        let url = "https://resources.tidal.com/videos/6878308/7758431/95eb42915fdd9c/640x640.mp4";
        assert_ne!(chave(url, 1280), chave(url, 320));
        assert_eq!(chave(url, 640), chave(url, 640));
        assert!(chave(url, 640).ends_with(".mp4"));
    }

    #[test]
    fn obter_baixa_no_miss_e_rele_do_disco() {
        let dir = tempfile::tempdir().unwrap();
        let url = "https://resources.tidal.com/videos/aa/bb/cc/320x320.mp4";
        let miss = obter(url, 320, dir.path(), None, || Some(vec![7u8; 8]));
        assert_eq!(miss, Some(vec![7u8; 8]));
        // O segundo acerto não pode encostar na rede.
        let hit = obter(url, 320, dir.path(), None, || panic!("rede no hit"));
        assert_eq!(hit, Some(vec![7u8; 8]));
    }

    #[test]
    fn eviccao_lru_respeita_o_teto() {
        let dir = tempfile::tempdir().unwrap();
        let velho = caminho_para("https://x/videos/u1/80x80.mp4", 80, dir.path());
        let medio = caminho_para("https://x/videos/u2/80x80.mp4", 80, dir.path());
        let novo = caminho_para("https://x/videos/u3/80x80.mp4", 80, dir.path());
        guardar(
            "https://x/videos/u1/80x80.mp4",
            80,
            dir.path(),
            None,
            &[1u8; 10],
        )
        .unwrap();
        guardar(
            "https://x/videos/u2/80x80.mp4",
            80,
            dir.path(),
            None,
            &[2u8; 10],
        )
        .unwrap();
        guardar(
            "https://x/videos/u3/80x80.mp4",
            80,
            dir.path(),
            None,
            &[3u8; 10],
        )
        .unwrap();
        retroceder(&velho, 300);
        retroceder(&medio, 200);
        retroceder(&novo, 100);
        // 30 bytes em 3 arquivos, teto para 2: o mais velho cai.
        evictar(dir.path(), 20, None);
        assert!(!velho.exists(), "o mais velho cai");
        assert!(medio.exists());
        assert!(novo.exists());
    }

    #[test]
    fn unlimited_nunca_evicta() {
        let dir = tempfile::tempdir().unwrap();
        guardar(
            "https://x/videos/u1/80x80.mp4",
            80,
            dir.path(),
            None,
            &[1u8; 10],
        )
        .unwrap();
        guardar(
            "https://x/videos/u2/80x80.mp4",
            80,
            dir.path(),
            None,
            &[2u8; 10],
        )
        .unwrap();
        let hit = obter(
            "https://x/videos/u3/80x80.mp4",
            80,
            dir.path(),
            None,
            || Some(vec![3u8; 10]),
        );
        assert_eq!(hit, Some(vec![3u8; 10]));
        assert_eq!(tamanho_atual(dir.path()), 30);
    }

    #[test]
    fn purge_esvazia_o_dir() {
        let dir = tempfile::tempdir().unwrap();
        guardar(
            "https://x/videos/u1/80x80.mp4",
            80,
            dir.path(),
            None,
            &[1u8; 10],
        )
        .unwrap();
        purge(dir.path()).unwrap();
        assert!(dir.path().is_dir());
        assert_eq!(tamanho_atual(dir.path()), 0);
    }

    #[test]
    fn passo_do_slider_mapeia_os_cinco_pontos() {
        assert_eq!(passo_do_slider(0.25, false), 0);
        assert_eq!(passo_do_slider(0.5, false), 1);
        assert_eq!(passo_do_slider(1.0, false), 2);
        assert_eq!(passo_do_slider(2.0, false), 3);
        assert_eq!(passo_do_slider(2.0, true), 4);
        assert_eq!(passo_do_slider(0.25, true), 4);
    }

    #[test]
    fn aplicar_passo_ultimo_e_sem_limite_e_preserva_gb() {
        assert_eq!(aplicar_passo(4, 1.0), (1.0, true));
        assert_eq!(aplicar_passo(4, 0.5), (0.5, true));
    }

    #[test]
    fn aplicar_passo_voltar_restaura_limite() {
        assert_eq!(aplicar_passo(0, 1.0), (0.25, false));
        assert_eq!(aplicar_passo(1, 1.0), (0.5, false));
        assert_eq!(aplicar_passo(2, 2.0), (1.0, false));
        assert_eq!(aplicar_passo(3, 0.25), (2.0, false));
    }

    #[test]
    fn ida_e_volta_nao_perde_o_limite() {
        for (gb, passo) in [(0.25, 0), (0.5, 1), (1.0, 2), (2.0, 3)] {
            assert_eq!(passo_do_slider(gb, false), passo);
            // Vai ao sem-limite e volta: o limite anterior reaparece.
            let (gb_ida, sem_limite) = aplicar_passo(4, gb);
            assert!(sem_limite);
            assert_eq!(passo_do_slider(gb_ida, sem_limite), 4);
            assert_eq!(aplicar_passo(passo, gb_ida), (gb, false));
        }
    }

    #[test]
    fn teto_zero_ou_unlimited_e_sem_limite() {
        assert_eq!(max_bytes_das_settings(0.0, false), None);
        assert_eq!(max_bytes_das_settings(1.0, true), None);
        assert_eq!(max_bytes_das_settings(1.0, false), Some(1024 * 1024 * 1024));
    }

    /// Recua o mtime em `secs` (o LRU da fixture, sem depender do
    /// relógio entre as gravações).
    #[cfg(unix)]
    fn retroceder(caminho: &Path, secs: i64) {
        use std::ffi::CString;
        use std::os::unix::ffi::OsStrExt;
        let fio = CString::new(caminho.as_os_str().as_bytes()).unwrap();
        let agora = std::time::SystemTime::now();
        let alvo = agora
            .checked_sub(std::time::Duration::from_secs(secs as u64))
            .unwrap();
        let secs = alvo
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as libc::time_t;
        let tempos = [
            libc::timespec {
                tv_sec: secs,
                tv_nsec: 0,
            },
            libc::timespec {
                tv_sec: secs,
                tv_nsec: 0,
            },
        ];
        // SAFETY: `fio` é um NUL-terminado válido e `tempos` vive na
        // pilha até o retorno; só ajusta atime/mtime do arquivo.
        let rc = unsafe { libc::utimensat(libc::AT_FDCWD, fio.as_ptr(), tempos.as_ptr(), 0) };
        assert_eq!(rc, 0);
    }

    #[cfg(not(unix))]
    fn retroceder(_caminho: &Path, _secs: i64) {
        unimplemented!("fixture de mtime só no unix");
    }
}
