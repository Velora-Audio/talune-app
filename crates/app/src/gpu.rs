//! A preferência pela GPU dedicada: o ambiente a aplicar antes do init
//! do GPUI.
//!
//! O `DRI_PRIME=1` (Mesa, no Linux) é lido pelo carregador antes de a
//! janela existir, então ele é definido no `main` antes de o GPUI iniciar
//! — mudar depois não vale. A ordem dentro do wgpu (discreta antes da
//! integrada, com teste de superfície por adaptador) já mora no toolkit;
//! aqui só entra o ambiente e o log.

/// A variável que escolhe a discreta no Mesa (só Linux).
pub const DRI_PRIME_VAR: &str = "DRI_PRIME";

/// O valor que pede a discreta no Mesa.
pub const DRI_PRIME_DISCRETE: &str = "1";

/// Monta o ajuste de ambiente da preferência pela dedicada a partir das
/// configurações e do ambiente atual, sem tocar no processo (pura, para
/// teste): com a preferência ligada e sem `DRI_PRIME` do usuário, pede a
/// discreta; senão, nada muda (o `DRI_PRIME` do usuário nunca é
/// sobrescrito).
pub fn discrete_gpu_env(
    prefer_discrete: bool,
    current_dri_prime: Option<&str>,
) -> Option<(&'static str, &'static str)> {
    (prefer_discrete && current_dri_prime.is_none()).then_some((DRI_PRIME_VAR, DRI_PRIME_DISCRETE))
}

/// Aplica a preferência no processo, antes do init do GPUI: no Linux,
/// define `DRI_PRIME=1` quando o usuário não definiu; nas demais
/// plataformas, nada há a definir (a ordem do wgpu já prefere a discreta).
/// Devolve se definiu.
pub fn apply_discrete_gpu_env(prefer_discrete: bool) -> bool {
    #[cfg(target_os = "linux")]
    {
        if discrete_gpu_env(
            prefer_discrete,
            std::env::var(DRI_PRIME_VAR).ok().as_deref(),
        )
        .is_some()
        {
            // SAFETY: corre antes de qualquer thread do app existir.
            unsafe { std::env::set_var(DRI_PRIME_VAR, DRI_PRIME_DISCRETE) };
            return true;
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = prefer_discrete;
    }
    false
}

/// O rótulo da linha "GPU" em Ajustes → Sobre: o nome do adaptador em
/// uso, aparado e sem o sufixo de backend que o wgpu registra
/// ("... (Vulkan)", "... (Metal)"). Sem nome (ou vazio), cai em
/// "Padrão do sistema". Nunca cita variável de ambiente: a troca de GPU
/// exige reiniciar o app, então `DRI_PRIME` não aparece aqui.
pub fn gpu_display_label(adapter_name: Option<&str>) -> String {
    let Some(nome) = adapter_name.map(str::trim).filter(|n| !n.is_empty()) else {
        return "Padrão do sistema".to_string();
    };
    sem_sufixo_backend(nome).to_string()
}

/// Tira um sufixo " (Backend)" do nome que o wgpu registra ("...
/// (Vulkan)", "... (Metal)", "... (Dx12)"). Parênteses internos ficam
/// intactos ("Intel(R) ..."), porque só o grupo final conta — e só
/// quando o conteúdo é um backend conhecido.
fn sem_sufixo_backend(nome: &str) -> &str {
    let atual = nome.trim_end();
    let (Some(aberto), true) = (atual.rfind('('), atual.ends_with(')')) else {
        return atual;
    };
    let dentro = atual[aberto + 1..atual.len() - 1]
        .trim()
        .to_ascii_lowercase();
    if matches!(
        dentro.as_str(),
        "vulkan" | "metal" | "dx12" | "dx11" | "gl" | "opengl" | "gles" | "webgpu"
    ) {
        atual[..aberto].trim_end()
    } else {
        atual
    }
}

/// Decide o retry da abertura da janela: só quando o app aplicou
/// `DRI_PRIME=1` e a primeira abertura falhou — aí tenta uma vez sem ele
/// (a discreta pode sumir no Wayland híbrido). Pura, para teste.
pub fn should_retry_without_dri_prime(applied_dri_prime: bool, first_open_failed: bool) -> bool {
    applied_dri_prime && first_open_failed
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A linha GPU mostra o nome do adaptador em uso, sem o sufixo de
    /// backend que o wgpu registra ("(Vulkan)").
    #[test]
    fn gpu_label_usa_o_nome_do_adaptador() {
        assert_eq!(
            gpu_display_label(Some("  NVIDIA GeForce RTX 4060 (Vulkan)  ")),
            "NVIDIA GeForce RTX 4060"
        );
        assert_eq!(
            gpu_display_label(Some("Intel Iris Xe Graphics")),
            "Intel Iris Xe Graphics"
        );
    }

    /// Sem nome de adaptador (ou vazio), a linha cai no padrão.
    #[test]
    fn gpu_label_sem_nome_e_padrao() {
        assert_eq!(gpu_display_label(None), "Padrão do sistema");
        assert_eq!(gpu_display_label(Some("")), "Padrão do sistema");
        assert_eq!(gpu_display_label(Some("   ")), "Padrão do sistema");
    }

    /// A linha nunca cita variável de ambiente: nada de `DRI_PRIME`.
    #[test]
    fn gpu_label_nunca_cita_variavel_de_ambiente() {
        for rotulo in [
            gpu_display_label(Some("NVIDIA GeForce RTX 4060 (Vulkan)")),
            gpu_display_label(None),
            gpu_display_label(Some("")),
        ] {
            assert!(!rotulo.contains("DRI_PRIME"), "rótulo: {rotulo}");
        }
    }

    /// Sem `DRI_PRIME` aplicado pelo app, nunca há retry — mesmo que a
    /// abertura tenha falhado (a falha é de outra causa).
    #[test]
    fn sem_dri_prime_aplicado_nao_tenta_de_novo() {
        assert!(!should_retry_without_dri_prime(false, false));
        assert!(!should_retry_without_dri_prime(false, true));
    }

    /// Com o `DRI_PRIME` aplicado mas a janela abrindo bem, nada a refazer.
    #[test]
    fn dri_prime_aplicado_e_janela_ok_nao_tenta_de_novo() {
        assert!(!should_retry_without_dri_prime(true, false));
    }

    /// Com o `DRI_PRIME` aplicado e a primeira abertura falhando, tenta de
    /// novo sem ele (uma vez, no `main`).
    #[test]
    fn dri_prime_aplicado_e_janela_falhou_tenta_sem_ele() {
        assert!(should_retry_without_dri_prime(true, true));
    }
}
