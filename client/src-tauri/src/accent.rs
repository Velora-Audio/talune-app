pub const EVENTO: &str = "talune://accent";
pub const LIMIAR_CONTRASTE: f64 = 3.0;
pub const SUPERFICIE_MAIS_CLARA_DO_APP: Cor = Cor::nova(0x30, 0x30, 0x36);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cor {
    pub vermelho: u8,
    pub verde: u8,
    pub azul: u8,
}

impl Cor {
    pub const fn nova(vermelho: u8, verde: u8, azul: u8) -> Self {
        Self {
            vermelho,
            verde,
            azul,
        }
    }

    pub fn como_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.vermelho, self.verde, self.azul)
    }
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn cor_dos_componentes(vermelho: f64, verde: f64, azul: f64) -> Cor {
    Cor::nova(canal(vermelho), canal(verde), canal(azul))
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn canal(valor: f64) -> u8 {
    (valor.clamp(0.0, 1.0) * 255.0).round() as u8
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModoDoAccent {
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    Automatico,
    Especifico,
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn modo_pelos_defaults(escolha: Option<isize>) -> ModoDoAccent {
    if escolha.is_some() {
        ModoDoAccent::Especifico
    } else {
        ModoDoAccent::Automatico
    }
}

fn canal_normalizado(valor: u8) -> f64 {
    f64::from(valor) / 255.0
}

fn canal_linear(valor: u8) -> f64 {
    let normalizado = canal_normalizado(valor);
    if normalizado <= 0.04045 {
        normalizado / 12.92
    } else {
        ((normalizado + 0.055) / 1.055).powf(2.4)
    }
}

pub fn luminancia_relativa(cor: Cor) -> f64 {
    0.2126 * canal_linear(cor.vermelho)
        + 0.7152 * canal_linear(cor.verde)
        + 0.0722 * canal_linear(cor.azul)
}

pub fn contraste(primeira: Cor, segunda: Cor) -> f64 {
    let a = luminancia_relativa(primeira);
    let b = luminancia_relativa(segunda);
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

pub fn accent_legivel(origem: Option<Cor>) -> Option<String> {
    let cor = origem?;
    if contraste(cor, SUPERFICIE_MAIS_CLARA_DO_APP) < LIMIAR_CONTRASTE {
        return None;
    }
    Some(cor.como_hex())
}

pub fn accent_publicavel(modo: ModoDoAccent, origem: Option<Cor>) -> Option<String> {
    match modo {
        ModoDoAccent::Automatico => None,
        ModoDoAccent::Especifico => accent_legivel(origem),
    }
}

pub fn accent_atual() -> Option<String> {
    accent_publicavel(modo_do_sistema(), accent_do_sistema())
}

#[derive(Debug, Default)]
pub struct AccentPublicado {
    valor: Option<String>,
}

impl AccentPublicado {
    pub fn valor(&self) -> Option<String> {
        self.valor.clone()
    }

    pub fn atualizar(&mut self, novo: Option<String>) -> bool {
        if self.valor == novo {
            return false;
        }
        self.valor = novo;
        true
    }
}

#[cfg(target_os = "macos")]
pub fn modo_do_sistema() -> ModoDoAccent {
    use objc2_foundation::{ns_string, NSUserDefaults};

    let padroes = NSUserDefaults::standardUserDefaults();
    let chave = ns_string!("AppleAccentColor");
    let escolha = padroes
        .objectForKey(chave)
        .map(|_| padroes.integerForKey(chave));
    modo_pelos_defaults(escolha)
}

#[cfg(target_os = "macos")]
pub fn accent_do_sistema() -> Option<Cor> {
    use objc2_app_kit::{NSColor, NSColorSpace};

    let accent = NSColor::controlAccentColor();
    let espaco = NSColorSpace::sRGBColorSpace();
    let convertido = accent.colorUsingColorSpace(&espaco)?;
    Some(cor_dos_componentes(
        convertido.redComponent(),
        convertido.greenComponent(),
        convertido.blueComponent(),
    ))
}

#[cfg(windows)]
pub fn modo_do_sistema() -> ModoDoAccent {
    ModoDoAccent::Especifico
}

#[cfg(windows)]
pub fn accent_do_sistema() -> Option<Cor> {
    use windows::UI::ViewManagement::{UIColorType, UISettings};

    let configuracoes = UISettings::new().ok()?;
    let cor = configuracoes.GetColorValue(UIColorType::Accent).ok()?;
    Some(Cor::nova(cor.R, cor.G, cor.B))
}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn modo_do_sistema() -> ModoDoAccent {
    ModoDoAccent::Automatico
}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn accent_do_sistema() -> Option<Cor> {
    None
}

#[cfg(test)]
mod tests {
    use super::{
        accent_legivel, accent_publicavel, contraste, cor_dos_componentes, luminancia_relativa,
        modo_pelos_defaults, AccentPublicado, Cor, ModoDoAccent, SUPERFICIE_MAIS_CLARA_DO_APP,
    };

    #[test]
    fn preto_e_branco_ficam_no_contraste_maximo() {
        let medido = contraste(Cor::nova(0, 0, 0), Cor::nova(255, 255, 255));

        assert!((medido - 21.0).abs() < 0.01);
    }

    #[test]
    fn luminancia_do_preto_e_zero_e_do_branco_e_um() {
        assert!(luminancia_relativa(Cor::nova(0, 0, 0)).abs() < f64::EPSILON);
        assert!((luminancia_relativa(Cor::nova(255, 255, 255)) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn cor_legivel_vira_hex_maiusculo() {
        assert_eq!(
            accent_legivel(Some(Cor::nova(0x12, 0xab, 0x3c))),
            Some("#12AB3C".to_string())
        );
    }

    #[test]
    fn accent_igual_ao_fundo_do_app_nao_e_publicado() {
        assert_eq!(accent_legivel(Some(SUPERFICIE_MAIS_CLARA_DO_APP)), None);
    }

    #[test]
    fn grafite_escuro_perde_para_o_accent_padrao() {
        assert_eq!(accent_legivel(Some(Cor::nova(0x22, 0x22, 0x22))), None);
    }

    #[test]
    fn cinza_medio_fica_abaixo_do_limiar() {
        assert_eq!(accent_legivel(Some(Cor::nova(0x78, 0x78, 0x78))), None);
    }

    #[test]
    fn cinza_claro_passa_do_limiar() {
        assert_eq!(
            accent_legivel(Some(Cor::nova(0x8c, 0x8c, 0x8c))),
            Some("#8C8C8C".to_string())
        );
    }

    #[test]
    fn azul_padrao_do_mac_passa_no_fundo_mais_claro() {
        assert_eq!(
            accent_legivel(Some(Cor::nova(0x00, 0x7a, 0xff))),
            Some("#007AFF".to_string())
        );
    }

    #[test]
    fn accent_do_design_continua_legivel_no_fundo_mais_claro() {
        assert_eq!(
            accent_legivel(Some(Cor::nova(0x33, 0xff, 0xee))),
            Some("#33FFEE".to_string())
        );
    }

    #[test]
    fn sem_accent_do_sistema_nada_e_publicado() {
        assert_eq!(accent_legivel(None), None);
    }

    #[test]
    fn multicolor_dos_defaults_fica_automatico() {
        assert_eq!(modo_pelos_defaults(None), ModoDoAccent::Automatico);
    }

    #[test]
    fn cor_escolhida_nos_defaults_fica_especifica() {
        assert_eq!(modo_pelos_defaults(Some(4)), ModoDoAccent::Especifico);
    }

    #[test]
    fn codigo_zero_dos_defaults_ainda_e_cor_escolhida() {
        assert_eq!(modo_pelos_defaults(Some(0)), ModoDoAccent::Especifico);
    }

    #[test]
    fn automatico_nao_publica_o_azul_de_fallback_do_sistema() {
        assert_eq!(
            accent_publicavel(ModoDoAccent::Automatico, Some(Cor::nova(0x00, 0x7a, 0xff))),
            None
        );
    }

    #[test]
    fn cor_escolhida_publica_o_accent() {
        assert_eq!(
            accent_publicavel(ModoDoAccent::Especifico, Some(Cor::nova(0x00, 0x7a, 0xff))),
            Some("#007AFF".to_string())
        );
    }

    #[test]
    fn cor_escolhida_abaixo_do_limiar_nao_publica() {
        assert_eq!(
            accent_publicavel(ModoDoAccent::Especifico, Some(Cor::nova(0x22, 0x22, 0x22))),
            None
        );
    }

    #[test]
    fn especifico_sem_cor_nao_publica() {
        assert_eq!(accent_publicavel(ModoDoAccent::Especifico, None), None);
    }

    #[test]
    fn componentes_fracionarios_arredondam_para_oito_bits() {
        assert_eq!(cor_dos_componentes(0.5, 0.25, 1.0), Cor::nova(128, 64, 255));
    }

    #[test]
    fn componentes_fora_da_faixa_saturam() {
        assert_eq!(cor_dos_componentes(-0.5, 1.5, 0.0), Cor::nova(0, 255, 0));
    }

    #[test]
    fn accent_publicado_so_avisa_quando_o_valor_muda() {
        let mut estado = AccentPublicado::default();

        assert!(estado.atualizar(Some("#007AFF".to_string())));
        assert!(!estado.atualizar(Some("#007AFF".to_string())));
        assert!(estado.atualizar(None));
        assert!(!estado.atualizar(None));
        assert!(estado.atualizar(Some("#33FFEE".to_string())));
    }

    #[test]
    fn accent_publicado_devolve_o_ultimo_valor_aceito() {
        let mut estado = AccentPublicado::default();
        estado.atualizar(Some("#007AFF".to_string()));

        assert_eq!(estado.valor(), Some("#007AFF".to_string()));

        estado.atualizar(None);

        assert_eq!(estado.valor(), None);
    }
}
