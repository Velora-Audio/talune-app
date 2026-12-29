//! Governador de qualidade da capa animada: reduz a resolução do
//! `loop` quando a descodificação atrasa e desiste no nível mais baixo.

/// Escada de larguras-alvo (px) da capa animada, do nível mais alto ao mais baixo.
pub const LADDER: [u32; 4] = [1280, 750, 640, 320];

/// Nome do ficheiro onde o nível persiste dentro do diretório de estado.
const TIER_FILE: &str = "video_tier";

/// Sufixo do ficheiro do programa (`video_tier-sw`): o hardware nunca
/// persiste nada e recomeça sempre no topo.
const TIER_SUFFIX_SW: &str = "-sw";

/// De que descodificador sai o quadro: o programa (OpenH264) aprende o
/// nível em disco; o hardware (VA-API) recomeça sempre no topo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecoderKind {
    Hardware,
    Software,
}

/// Quantas observações lentas seguidas disparam a descida de nível.
const SLOW_STREAK: u32 = 30;

/// Peso da média móvel exponencial da descodificação.
const EMA_ALPHA: f64 = 0.2;

/// Validade do nível guardado em disco.
const TIER_TTL: std::time::Duration = std::time::Duration::from_secs(7 * 24 * 60 * 60);

/// Decisão do governador após uma observação de descodificação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// Manter o nível atual.
    Keep,
    /// Descer um nível na escada.
    StepDown,
    /// Já no nível mais baixo: desistir do `loop` animado.
    GiveUp,
}

/// Governador de qualidade: média móvel da descodificação contra o
/// orçamento do ritmo (`1000/fps`) e descida de nível após 30
/// observações lentas seguidas.
#[derive(Debug)]
pub struct Governor {
    tier: usize,
    budget_ms: f64,
    ema_ms: f64,
    streak: u32,
}

impl Governor {
    /// Novo governador no `start_tier` (limitado à escada) com o ritmo
    /// `fps` (saneado por [`crate::video_cover::effective_fps`]).
    pub fn new(start_tier: usize, fps: f64) -> Self {
        let fps = crate::video_cover::effective_fps(fps);
        Self {
            tier: start_tier.min(LADDER.len() - 1),
            budget_ms: 1000.0 / fps,
            ema_ms: 0.0,
            streak: 0,
        }
    }

    /// Regista uma descodificação e devolve a decisão. A primeira
    /// observação funda a média; a sequência lenta zera quando a média
    /// volta para dentro do orçamento.
    pub fn observe(&mut self, decode: std::time::Duration) -> Decision {
        let ms = decode.as_secs_f64() * 1000.0;
        self.ema_ms = if self.ema_ms == 0.0 {
            ms
        } else {
            EMA_ALPHA * ms + (1.0 - EMA_ALPHA) * self.ema_ms
        };
        if self.ema_ms > self.budget_ms {
            self.streak += 1;
        } else {
            self.streak = 0;
            return Decision::Keep;
        }
        if self.streak >= SLOW_STREAK {
            self.streak = 0;
            if self.tier + 1 >= LADDER.len() {
                return Decision::GiveUp;
            }
            self.tier += 1;
            return Decision::StepDown;
        }
        Decision::Keep
    }
}

/// Nível inicial: programa por programa cai para o mais baixo; senão
/// usa o guardado (quando válido) ou o mais alto.
pub fn start_tier(software_adapter: bool, saved: Option<usize>) -> usize {
    if software_adapter {
        return LADDER.len() - 1;
    }
    match saved {
        Some(tier) if tier < LADDER.len() => tier,
        _ => 0,
    }
}

/// Lê o nível guardado do `kind` em `dir`: com hardware, sempre
/// `None` (o topo); com programa, o `video_tier-sw`, com retorno ao
/// `video_tier` antigo sem sufixo. `None` quando falta, está corrompido
/// ou fora da escada. Passados 7 dias (V2), a volta é um nível acima do
/// guardado (`saturating_sub`, que segura o topo).
pub fn load_tier(dir: &std::path::Path, kind: DecoderKind) -> Option<usize> {
    if kind == DecoderKind::Hardware {
        return None;
    }
    let proprio = dir.join(format!("{TIER_FILE}{TIER_SUFFIX_SW}"));
    ler_nivel(&proprio).or_else(|| ler_nivel(&dir.join(TIER_FILE)))
}

/// Lê e valida um ficheiro de nível (`None` quando falta, está
/// corrompido ou fora da escada), com o retorno de 7 dias.
fn ler_nivel(caminho: &std::path::Path) -> Option<usize> {
    let raw = std::fs::read_to_string(caminho).ok()?;
    let tier: usize = raw.trim().parse().ok()?;
    if tier >= LADDER.len() {
        return None;
    }
    let expirado = std::fs::metadata(caminho)
        .ok()
        .and_then(|meta| meta.modified().ok())
        .and_then(|modified| std::time::SystemTime::now().duration_since(modified).ok())
        .is_some_and(|idade| idade > TIER_TTL);
    Some(if expirado {
        tier.saturating_sub(1)
    } else {
        tier
    })
}

/// Guarda do rebaixamento: com a recarga pendente (o stream novo
/// ainda não pousou), um segundo `StepDown` é ignorado (`None`);
/// senão devolve o nível seguinte, limitado ao mais baixo.
pub fn step_down_tier(tier: usize, reload_pending: bool) -> Option<usize> {
    if reload_pending {
        return None;
    }
    Some((tier + 1).min(LADDER.len() - 1))
}

/// Guarda o nível do `kind` em `dir` (melhor esforço, sem erro): só o
/// programa persiste (`video_tier-sw`); com hardware, não escreve nada.
pub fn save_tier(dir: &std::path::Path, kind: DecoderKind, tier: usize) {
    if kind == DecoderKind::Hardware {
        return;
    }
    if std::fs::create_dir_all(dir).is_err() {
        return;
    }
    std::fs::write(
        dir.join(format!("{TIER_FILE}{TIER_SUFFIX_SW}")),
        tier.to_string(),
    )
    .ok();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn keeps_when_fast() {
        let mut gov = Governor::new(0, 30.0);
        for _ in 0..100 {
            assert!(matches!(
                gov.observe(Duration::from_millis(3)),
                Decision::Keep
            ));
        }
    }

    #[test]
    fn steps_down_when_slow() {
        let mut gov = Governor::new(0, 30.0);
        // Desce a escada inteira só por decisão, sem espiar o nível:
        // três StepDown (0→1→2→3) e a desistência no mais baixo.
        for _ in 0..3 {
            for _ in 0..29 {
                gov.observe(Duration::from_millis(80));
            }
            assert!(matches!(
                gov.observe(Duration::from_millis(80)),
                Decision::StepDown
            ));
        }
        for _ in 0..29 {
            gov.observe(Duration::from_millis(80));
        }
        assert!(matches!(
            gov.observe(Duration::from_millis(80)),
            Decision::GiveUp
        ));
    }

    #[test]
    fn gives_up_at_lowest() {
        let mut gov = Governor::new(LADDER.len() - 1, 30.0);
        for _ in 0..29 {
            gov.observe(Duration::from_millis(80));
        }
        assert!(matches!(
            gov.observe(Duration::from_millis(80)),
            Decision::GiveUp
        ));
    }

    #[test]
    fn no_flap_on_spike() {
        let mut gov = Governor::new(0, 30.0);
        for _ in 0..10 {
            assert!(matches!(
                gov.observe(Duration::from_millis(3)),
                Decision::Keep
            ));
        }
        assert!(matches!(
            gov.observe(Duration::from_millis(80)),
            Decision::Keep
        ));
        for _ in 0..10 {
            assert!(matches!(
                gov.observe(Duration::from_millis(3)),
                Decision::Keep
            ));
        }
    }

    #[test]
    fn start_tier_software_is_lowest() {
        assert_eq!(start_tier(true, Some(0)), LADDER.len() - 1);
        assert_eq!(start_tier(true, None), LADDER.len() - 1);
        assert_eq!(start_tier(false, Some(2)), 2);
        assert_eq!(start_tier(false, None), 0);
    }

    fn unique_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "talune-video-quality-{}-{}-{}",
            std::process::id(),
            tag,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn tier_file_roundtrip_and_corrupt_is_none() {
        use super::DecoderKind::Software;
        let dir = unique_dir("roundtrip");
        assert_eq!(load_tier(&dir, Software), None);
        save_tier(&dir, Software, 2);
        assert_eq!(load_tier(&dir, Software), Some(2));
        std::fs::write(dir.join("video_tier-sw"), "lixo").unwrap();
        assert_eq!(load_tier(&dir, Software), None);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn expirado_apos_7_dias_tenta_um_nivel_acima() {
        use super::DecoderKind::Software;
        let dir = unique_dir("expirado");
        save_tier(&dir, Software, 2);
        assert_eq!(load_tier(&dir, Software), Some(2));
        // Envelhece o mtime para além do TTL: a volta é um nível acima.
        let velho = std::time::SystemTime::now() - TIER_TTL - std::time::Duration::from_secs(60);
        std::fs::File::options()
            .write(true)
            .open(dir.join("video_tier-sw"))
            .unwrap()
            .set_modified(velho)
            .unwrap();
        assert_eq!(load_tier(&dir, Software), Some(1));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn expirado_no_topo_continua_no_topo() {
        use super::DecoderKind::Software;
        let dir = unique_dir("expirado-topo");
        save_tier(&dir, Software, 0);
        let velho = std::time::SystemTime::now() - TIER_TTL - std::time::Duration::from_secs(60);
        std::fs::File::options()
            .write(true)
            .open(dir.join("video_tier-sw"))
            .unwrap()
            .set_modified(velho)
            .unwrap();
        assert_eq!(load_tier(&dir, Software), Some(0));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn fresco_devolve_o_nivel_guardado() {
        use super::DecoderKind::Software;
        let dir = unique_dir("fresco");
        save_tier(&dir, Software, 2);
        assert_eq!(load_tier(&dir, Software), Some(2));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn hardware_ignora_tier_salvo() {
        use super::DecoderKind::{Hardware, Software};
        let dir = unique_dir("hw-ignora");
        save_tier(&dir, Software, 2);
        // O hardware recomeça sempre no topo, mesmo com nível guardado.
        assert_eq!(load_tier(&dir, Hardware), None);
        // E nunca escreve: nada de ficheiro novo para o hardware.
        save_tier(&dir, Hardware, 3);
        assert_eq!(load_tier(&dir, Hardware), None);
        assert_eq!(load_tier(&dir, Software), Some(2));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn software_usa_arquivo_proprio() {
        use super::DecoderKind::Software;
        let dir = unique_dir("sw-proprio");
        save_tier(&dir, Software, 2);
        // O programa guarda no `video_tier-sw`; o antigo sem sufixo some.
        assert_eq!(
            std::fs::read_to_string(dir.join("video_tier-sw")).unwrap(),
            "2"
        );
        assert!(!dir.join("video_tier").exists());
        assert_eq!(load_tier(&dir, Software), Some(2));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn arquivo_antigo_sem_sufixo_vale_para_software() {
        use super::DecoderKind::Software;
        let dir = unique_dir("legado");
        // Migração de antes do sufixo: só existe o `video_tier` antigo.
        std::fs::write(dir.join("video_tier"), "1").unwrap();
        assert_eq!(load_tier(&dir, Software), Some(1));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn recarga_pendente_ignora_o_segundo_stepdown() {
        assert_eq!(step_down_tier(0, true), None);
        assert_eq!(step_down_tier(2, true), None);
    }

    #[test]
    fn sem_pendencia_desce_um_nivel_no_teto() {
        assert_eq!(step_down_tier(0, false), Some(1));
        assert_eq!(step_down_tier(2, false), Some(3));
        assert_eq!(
            step_down_tier(LADDER.len() - 1, false),
            Some(LADDER.len() - 1)
        );
    }

    #[test]
    fn fps_zero_does_not_panic() {
        let mut gov = Governor::new(0, 0.0);
        assert!(matches!(
            gov.observe(Duration::from_millis(3)),
            Decision::Keep
        ));
    }
}
