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
