//! O cache em disco das capas fixas (jpg 1280 canônico).
//!
//! Guarda os BYTES do jpg ([`url_canonica_1280`]: uma URL, um arquivo,
//! qualquer que seja o tamanho pintado) em `cache/still-covers/`. A
//! leitura é read-through ([`obter`]): acerto volta do disco sem rede;
//! erro volta a baixar e guarda. A evicção é LRU por mtime
//! ([`evictar`]) enquanto passar do teto das fixas (1/3 do orçamento
//! único, ver [`orcamento_fixas`]); teto `None` (sem limite) nunca
//! evicta.
//!
//! Espelho do `cover_cache.rs` dos mp4 (mesma disciplina: acerto encosta
//! no arquivo, gravação poupa o recém-gravado), só para os jpg — sem
//! repartir o orçamento com os mp4 (eles ficam com os outros 2/3).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::ui::url_canonica_1280;

/// A extensão dos arquivos guardados (só entra jpg).
const EXTENSAO: &str = "jpg";

/// O teto das fixas: 1/3 do orçamento único (`None` = sem limite, nunca
/// evicta) — vale com `unlimited` ligado ou `max_gb <= 0`.
///
/// O enchimento (pintura) vem no próximo lote; até lá, fora dos testes,
/// só a leitura existe ([`cover_src`] na shell).
#[allow(dead_code)]
pub fn orcamento_fixas(teto: Option<u64>) -> Option<u64> {
    teto.map(|t| t / 3)
}

/// A chave do arquivo para `url`: a URL canônica 1280 sem o host, com
/// os separadores virando `-`. Só saem ASCII de arquivo.
pub fn chave(url: &str) -> String {
    let canonica = url_canonica_1280(url);
    let sem_query = canonica.split(['?', '#']).next().unwrap_or(&canonica);
    let apos_host = sem_query.split("://").nth(1).unwrap_or(sem_query);
    let mut partes: Vec<&str> = apos_host
        .split('/')
        .filter(|parte| !parte.is_empty())
        .collect();
    if partes.len() > 1 {
        partes.remove(0); // o host fora
    }
    if partes.first() == Some(&"images") {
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
    format!("{base}.{EXTENSAO}")
}

/// O caminho do `url` dentro de `cache_dir` (URL canônica 1280: um URL,
/// um arquivo).
pub fn caminho_para(url: &str, cache_dir: &Path) -> PathBuf {
    cache_dir.join(chave(url))
}

/// Encosta no mtime sem ler os bytes (o acerto do LRU no caminho
/// quente da pintura). Devolve `false` sem arquivo — quem chama baixa
/// de novo.
#[allow(dead_code)]
pub fn tocar(url: &str, cache_dir: &Path) -> bool {
    let caminho = caminho_para(url, cache_dir);
    if caminho.exists() {
        encostar(&caminho);
        true
    } else {
        false
    }
}

/// Lê do disco e encosta no mtime (o acerto conta no LRU). `None` em
/// qualquer falha — quem chama baixa de novo.
pub fn ler(url: &str, cache_dir: &Path) -> Option<Vec<u8>> {
    let caminho = caminho_para(url, cache_dir);
    let bytes = fs::read(&caminho).ok()?;
    encostar(&caminho);
    Some(bytes)
}

/// Guarda `bytes` e evicta o excedente (`None` = sem limite, nunca
/// evicta). Erro de disco não derruba quem chama.
#[allow(dead_code)]
pub fn guardar(
    url: &str,
    cache_dir: &Path,
    max_bytes: Option<u64>,
    bytes: &[u8],
) -> io::Result<()> {
    let caminho = caminho_para(url, cache_dir);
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
/// que voltar). `None` quando nem o disco nem a rede têm a capa.
#[allow(dead_code)]
pub fn obter(
    url: &str,
    cache_dir: &Path,
    max_bytes: Option<u64>,
    baixar: impl FnOnce() -> Option<Vec<u8>>,
) -> Option<Vec<u8>> {
    if let Some(bytes) = ler(url, cache_dir) {
        return Some(bytes);
    }
    let bytes = baixar()?;
    if bytes.is_empty() {
        return None;
    }
    let _ = guardar(url, cache_dir, max_bytes, &bytes);
    Some(bytes)
}

/// Expulsa os mais velhos (por mtime) até caber em `max_bytes`; poupa
/// `poupar` (o recém-gravado) no empate de relógio.
#[allow(dead_code)]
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

/// Apaga as capas guardadas (o botão "Excluir tudo" apaga as duas
/// espécies); o dir continua.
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
    fn chave_canonica_ignora_o_tamanho_pintado() {
        let pequena = "https://resources.tidal.com/images/a1b2/c3d4/80x80.jpg";
        let grande = "https://resources.tidal.com/images/a1b2/c3d4/640x640.jpg";
        assert_eq!(chave(pequena), chave(grande));
        assert!(chave(pequena).ends_with(".jpg"));
    }

    #[test]
    fn orcamentos_fecham_o_teto_unico() {
        // 1/3 das fixas + 2/3 dos mp4 = o teto das settings, sem sobra.
        for teto in [1u64, 3, 90, 1024 * 1024 * 1024] {
            let fixas = orcamento_fixas(Some(teto)).unwrap();
            let video = crate::cover_cache::orcamento_video(Some(teto)).unwrap();
            assert_eq!(fixas + video, teto);
            assert_eq!(fixas, teto / 3);
        }
        assert_eq!(orcamento_fixas(None), None);
        assert_eq!(crate::cover_cache::orcamento_video(None), None);
    }

    #[test]
    fn capa_fixa_obtem_do_disco_sem_rede_e_evicta_por_acesso() {
        let dir = tempfile::tempdir().unwrap();
        let url_640 = "https://resources.tidal.com/images/a1b2/c3d4/640x640.jpg";
        let url_320 = "https://resources.tidal.com/images/a1b2/c3d4/320x320.jpg";
        // Miss baixa e guarda uma vez só (URL canônica 1280 única).
        let miss = obter(url_640, dir.path(), None, || Some(vec![7u8; 10]));
        assert_eq!(miss, Some(vec![7u8; 10]));
        assert_eq!(
            caminho_para(url_640, dir.path()),
            caminho_para(url_320, dir.path())
        );
        // O mesmo UUID em outro tamanho sai do disco, sem rede.
        let hit = obter(url_320, dir.path(), None, || panic!("rede no hit"));
        assert_eq!(hit, Some(vec![7u8; 10]));

        // Enche o teto com duas vizinhas (30 bytes em 3 arquivos).
        let velha = caminho_para(
            "https://resources.tidal.com/images/e5/f6/100x100.jpg",
            dir.path(),
        );
        let media = caminho_para(
            "https://resources.tidal.com/images/e7/f8/100x100.jpg",
            dir.path(),
        );
        guardar(
            "https://resources.tidal.com/images/e5/f6/100x100.jpg",
            dir.path(),
            None,
            &[1u8; 10],
        )
        .unwrap();
        guardar(
            "https://resources.tidal.com/images/e7/f8/100x100.jpg",
            dir.path(),
            None,
            &[2u8; 10],
        )
        .unwrap();
        retroceder(&velha, 300);
        retroceder(&media, 200);
        // O acerto encosta na capa: ela é a mais nova na evicção.
        let _ = ler(url_640, dir.path());
        // Teto para 20: cai a mais velha (e5); a acessada fica.
        evictar(dir.path(), 20, None);
        assert!(!velha.exists(), "a mais velha cai");
        assert!(media.exists());
        assert!(
            caminho_para(url_640, dir.path()).exists(),
            "a acessada sobrevive"
        );
    }

    #[test]
    fn evictar_poupa_o_recem_gravado_mesmo_mais_velho() {
        let dir = tempfile::tempdir().unwrap();
        let a = "https://resources.tidal.com/images/e5/f6/100x100.jpg";
        let b = "https://resources.tidal.com/images/e7/f8/100x100.jpg";
        let c = "https://resources.tidal.com/images/e9/fa/100x100.jpg";
        guardar(a, dir.path(), None, &[1u8; 10]).unwrap();
        guardar(b, dir.path(), None, &[2u8; 10]).unwrap();
        guardar(c, dir.path(), None, &[3u8; 10]).unwrap();
        retroceder(&caminho_para(a, dir.path()), 300);
        retroceder(&caminho_para(b, dir.path()), 200);
        // Mesmo com o mtime mais velho de todos, o recém-gravado é
        // poupado: cai a mais velha entre as demais.
        let caminho_c = caminho_para(c, dir.path());
        retroceder(&caminho_c, 400);
        evictar(dir.path(), 20, Some(&caminho_c));
        assert!(caminho_c.exists(), "o recém-gravado é poupado");
        assert!(!caminho_para(a, dir.path()).exists(), "a mais velha cai");
        assert!(caminho_para(b, dir.path()).exists());
        assert_eq!(tamanho_atual(dir.path()), 20);
    }

    #[test]
    fn tocar_encosta_sem_ler_e_falha_sem_arquivo() {
        let dir = tempfile::tempdir().unwrap();
        let url = "https://resources.tidal.com/images/a1b2/c3d4/640x640.jpg";
        let vizinha = "https://resources.tidal.com/images/e5/f6/100x100.jpg";
        assert!(!tocar(url, dir.path()), "sem arquivo é miss");
        guardar(url, dir.path(), None, &[7u8; 10]).unwrap();
        guardar(vizinha, dir.path(), None, &[8u8; 10]).unwrap();
        let caminho = caminho_para(url, dir.path());
        retroceder(&caminho, 300);
        retroceder(&caminho_para(vizinha, dir.path()), 200);
        assert!(tocar(url, dir.path()), "com arquivo é hit");
        // O encosto rejuvenesceu: com teto para uma, cai a vizinha (sem
        // o encosto, a mais velha seria a própria capa).
        evictar(dir.path(), 10, None);
        assert!(caminho.exists(), "a encostada sobrevive");
        assert!(
            !caminho_para(vizinha, dir.path()).exists(),
            "a não encostada cai"
        );
    }

    #[test]
    fn purge_esvazia_o_dir() {
        let dir = tempfile::tempdir().unwrap();
        guardar(
            "https://resources.tidal.com/images/a1b2/c3d4/100x100.jpg",
            dir.path(),
            None,
            &[1u8; 10],
        )
        .unwrap();
        purge(dir.path()).unwrap();
        assert!(dir.path().is_dir());
        assert_eq!(tamanho_atual(dir.path()), 0);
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
