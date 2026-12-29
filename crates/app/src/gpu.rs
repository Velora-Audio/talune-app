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

/// A variável que prende o wgpu à discreta (tier 0 na ordem de
/// adaptadores do toolkit, acima da discreta>integrada — ver
/// `sort_adapters` em `vendor/gpui-fast-wgpu/src/wgpu_context.rs`).
pub const ZED_DEVICE_ID_VAR: &str = "ZED_DEVICE_ID";

/// A raiz do sysfs com as placas DRM (`/sys/class/drm`).
#[cfg(target_os = "linux")]
pub(crate) const SYSFS_DRM: &str = "/sys/class/drm";

/// Os fabricantes que contam como GPU discreta: NVIDIA e AMD.
const DISCRETE_VENDORS: [u32; 2] = [0x10de, 0x1002];

/// Uma GPU PCI lida do sysfs (`card*/device/{vendor,device,boot_vga}`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PciGpu {
    /// O fabricante (`vendor`, ex. `0x10de`).
    pub vendor: u32,
    /// O modelo (`device`, ex. `0x2820`).
    pub device: u32,
    /// Se é a GPU de boot (`boot_vga`, a integrada/híbrida base).
    pub boot_vga: bool,
}

/// Devolve o id da discreta num sistema híbrido: o `device` da GPU que
/// não é boot VGA e cujo fabricante é NVIDIA ou AMD — mas só quando há
/// outra GPU (sozinha, ela já é a padrão e nada há a prender). Pura,
/// para teste.
pub fn discrete_device_id(gpus: &[PciGpu]) -> Option<u32> {
    if gpus.len() < 2 {
        return None;
    }
    gpus.iter()
        .find(|gpu| !gpu.boot_vga && DISCRETE_VENDORS.contains(&gpu.vendor))
        .map(|gpu| gpu.device)
}

/// Lê as GPUs de `<raiz>/card*/device/...`, tolerando arquivos
/// ausentes ou ilegíveis (placa incompleta é pulada, sem erro). Pura
/// quanto ao processo (só lê o diretório dado), para teste.
pub fn read_sysfs_gpus(raiz: &std::path::Path) -> Vec<PciGpu> {
    let mut placas: Vec<std::path::PathBuf> = Vec::new();
    let Ok(entradas) = std::fs::read_dir(raiz) else {
        return Vec::new();
    };
    for entrada in entradas.flatten() {
        let caminho = entrada.path();
        // Só `card` + dígitos é placa; conector (`card0-DP-1`) não conta.
        let eh_placa = caminho
            .file_name()
            .and_then(|nome| nome.to_str())
            .and_then(|nome| nome.strip_prefix("card"))
            .is_some_and(|resto| !resto.is_empty() && resto.bytes().all(|b| b.is_ascii_digit()));
        if eh_placa {
            placas.push(caminho);
        }
    }
    placas.sort();
    let mut gpus = Vec::with_capacity(placas.len());
    for placa in &placas {
        let pasta = placa.join("device");
        let (Some(vendor), Some(device)) = (
            ler_hex(&pasta.join("vendor")),
            ler_hex(&pasta.join("device")),
        ) else {
            continue;
        };
        gpus.push(PciGpu {
            vendor,
            device,
            boot_vga: ler_boot_vga(&pasta.join("boot_vga")),
        });
    }
    gpus
}

/// Lê um `vendor`/`device` do sysfs (`"0x10de\n"`); ausente ou
/// ilegível vira `None` (a placa é pulada).
fn ler_hex(caminho: &std::path::Path) -> Option<u32> {
    let texto = std::fs::read_to_string(caminho).ok()?;
    let digitos = texto.trim();
    let digitos = digitos
        .strip_prefix("0x")
        .or_else(|| digitos.strip_prefix("0X"))
        .unwrap_or(digitos);
    u32::from_str_radix(digitos, 16).ok()
}

/// Lê o `boot_vga` do sysfs (`"1\n"`); ausente ou ilegível conta como
/// falso (não é a GPU de boot).
fn ler_boot_vga(caminho: &std::path::Path) -> bool {
    std::fs::read_to_string(caminho)
        .map(|texto| texto.trim() == "1")
        .unwrap_or(false)
}

/// Monta o ajuste de `ZED_DEVICE_ID` a partir da preferência, do
/// ambiente atual e das GPUs do sysfs, sem tocar no processo (pura,
/// para teste): com a preferência ligada, sem `ZED_DEVICE_ID` do
/// usuário e com discreta no híbrido, prende o wgpu nela
/// (`"0x2820"`); senão, nada muda (o id do usuário nunca é
/// sobrescrito).
pub fn zed_device_env(
    prefer_discrete: bool,
    current: Option<&str>,
    gpus: &[PciGpu],
) -> Option<(&'static str, String)> {
    if !prefer_discrete || current.is_some() {
        return None;
    }
    discrete_device_id(gpus).map(|id| (ZED_DEVICE_ID_VAR, format!("0x{id:04x}")))
}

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

/// O que o app definiu no ambiente (para o retry remover só o seu,
/// nunca o `DRI_PRIME` que o usuário exportou).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AppliedGpuEnv {
    /// O app definiu `DRI_PRIME=1` (o usuário não tinha).
    pub dri_prime: bool,
    /// O app prendeu o wgpu via `ZED_DEVICE_ID` (o usuário não tinha).
    pub zed_device_id: bool,
}

impl AppliedGpuEnv {
    /// Se o app definiu alguma variável.
    pub fn any(&self) -> bool {
        self.dri_prime || self.zed_device_id
    }
}

/// As variáveis que o retry pode remover: só as que o app definiu.
/// Pura, para teste.
pub fn vars_to_unset(applied: &AppliedGpuEnv) -> Vec<&'static str> {
    if !applied.any() {
        return Vec::new();
    }
    let mut vars = Vec::with_capacity(2);
    if applied.dri_prime {
        vars.push(DRI_PRIME_VAR);
    }
    if applied.zed_device_id {
        vars.push(ZED_DEVICE_ID_VAR);
    }
    vars
}

/// Aplica a preferência no processo, antes do init do GPUI: no Linux,
/// define `DRI_PRIME=1` quando o usuário não definiu (para o Mesa) e
/// prende o wgpu à discreta via `ZED_DEVICE_ID` quando há híbrido com
/// NVIDIA/AMD; nas demais plataformas, nada há a definir (a ordem do
/// wgpu já prefere a discreta). Devolve o que o app definiu (cada
/// variável é registrada no log ao ser aplicada).
pub fn apply_discrete_gpu_env(prefer_discrete: bool) -> AppliedGpuEnv {
    #[cfg(target_os = "linux")]
    {
        let mut aplicado = AppliedGpuEnv::default();
        if discrete_gpu_env(
            prefer_discrete,
            std::env::var(DRI_PRIME_VAR).ok().as_deref(),
        )
        .is_some()
        {
            // SAFETY: corre antes de qualquer thread do app existir.
            unsafe { std::env::set_var(DRI_PRIME_VAR, DRI_PRIME_DISCRETE) };
            log::info!(target: "talune_app::perf", "GPU dedicada preferida: DRI_PRIME=1 aplicado");
            aplicado.dri_prime = true;
        }
        let gpus = read_sysfs_gpus(std::path::Path::new(SYSFS_DRM));
        if let Some((var, valor)) = zed_device_env(
            prefer_discrete,
            std::env::var(ZED_DEVICE_ID_VAR).ok().as_deref(),
            &gpus,
        ) {
            // SAFETY: corre antes de qualquer thread do app existir.
            unsafe { std::env::set_var(var, &valor) };
            log::info!(target: "talune_app::perf", "GPU dedicada preferida: {var}={valor}");
            aplicado.zed_device_id = true;
        }
        aplicado
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = prefer_discrete;
        AppliedGpuEnv::default()
    }
}

/// O rótulo da linha "GPU" em Ajustes → Sobre: o nome do adaptador em
/// uso, aparado e sem o sufixo de backend que o wgpu registra
/// ("... (Vulkan)", "... (Metal)"). Sem nome (ou vazio), cai no
/// `system_default` do catálogo (`gpu_system_default`). Nunca cita
/// variável de ambiente: a troca de GPU exige reiniciar o app, então
/// `DRI_PRIME` não aparece aqui.
pub fn gpu_display_label(adapter_name: Option<&str>, system_default: &str) -> String {
    let Some(nome) = adapter_name.map(str::trim).filter(|n| !n.is_empty()) else {
        return system_default.to_string();
    };
    sem_sufixo_backend(nome).to_string()
}

/// O fabricante da GPU em uso, do sysfs (a discreta quando o app a
/// prendeu, senão a de boot): "NVIDIA", "AMD" ou "Intel". `None`
/// quando desconhecido (lista vazia, sem boot VGA ou fabricante fora
/// dos três) — aí o chamador mostra o padrão do catálogo. Nunca inventa
/// modelo: só o fabricante, lido do sysfs. Pura, para teste.
pub fn gpu_vendor_label(gpus: &[PciGpu], discrete_applied: bool) -> Option<&'static str> {
    let alvo = if discrete_applied {
        gpus.iter()
            .find(|gpu| !gpu.boot_vga && DISCRETE_VENDORS.contains(&gpu.vendor))?
    } else {
        gpus.iter().find(|gpu| gpu.boot_vga)?
    };
    match alvo.vendor {
        0x10de => Some("NVIDIA"),
        0x1002 => Some("AMD"),
        0x8086 => Some("Intel"),
        _ => None,
    }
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
            gpu_display_label(
                Some("  NVIDIA GeForce RTX 4060 (Vulkan)  "),
                "Padrão do sistema"
            ),
            "NVIDIA GeForce RTX 4060"
        );
        assert_eq!(
            gpu_display_label(Some("Intel Iris Xe Graphics"), "Padrão do sistema"),
            "Intel Iris Xe Graphics"
        );
    }

    /// Sem nome de adaptador (ou vazio), a linha cai no padrão do catálogo.
    #[test]
    fn gpu_label_sem_nome_e_padrao() {
        assert_eq!(
            gpu_display_label(None, "Padrão do sistema"),
            "Padrão do sistema"
        );
        assert_eq!(
            gpu_display_label(Some(""), "Padrão do sistema"),
            "Padrão do sistema"
        );
        assert_eq!(
            gpu_display_label(Some("   "), "Padrão do sistema"),
            "Padrão do sistema"
        );
        assert_eq!(gpu_display_label(None, "System default"), "System default");
    }

    /// A linha nunca cita variável de ambiente: nada de `DRI_PRIME`.
    #[test]
    fn gpu_label_nunca_cita_variavel_de_ambiente() {
        for rotulo in [
            gpu_display_label(
                Some("NVIDIA GeForce RTX 4060 (Vulkan)"),
                "Padrão do sistema",
            ),
            gpu_display_label(None, "Padrão do sistema"),
            gpu_display_label(Some(""), "Padrão do sistema"),
        ] {
            assert!(!rotulo.contains("DRI_PRIME"), "rótulo: {rotulo}");
        }
    }

    /// Com a discreta aplicada no híbrido, o rótulo é o fabricante dela.
    #[test]
    fn gpu_vendor_label_discreta_aplicada() {
        let hibrido = |vendor: u32| {
            vec![
                PciGpu {
                    vendor: 0x8086,
                    device: 0xa7a0,
                    boot_vga: true,
                },
                PciGpu {
                    vendor,
                    device: 0x2820,
                    boot_vga: false,
                },
            ]
        };
        assert_eq!(gpu_vendor_label(&hibrido(0x10de), true), Some("NVIDIA"));
        assert_eq!(gpu_vendor_label(&hibrido(0x1002), true), Some("AMD"));
    }

    /// Sem discreta aplicada, o rótulo é o da GPU de boot (Intel só).
    #[test]
    fn gpu_vendor_label_boot_vga() {
        let gpus = vec![PciGpu {
            vendor: 0x8086,
            device: 0xa7a0,
            boot_vga: true,
        }];
        assert_eq!(gpu_vendor_label(&gpus, false), Some("Intel"));
        // Com a preferência ligada mas sem discreta aplicada, vale a boot.
        assert_eq!(gpu_vendor_label(&gpus, false), Some("Intel"));
    }

    /// Sem GPU conhecida, o rótulo é `None` (o catálogo mostra o padrão).
    #[test]
    fn gpu_vendor_label_desconhecido_e_none() {
        let vazias: Vec<PciGpu> = Vec::new();
        assert_eq!(gpu_vendor_label(&vazias, false), None);
        assert_eq!(gpu_vendor_label(&vazias, true), None);
        // Fabricante fora dos três conhecidos.
        let gpus = vec![PciGpu {
            vendor: 0x1234,
            device: 0x1111,
            boot_vga: true,
        }];
        assert_eq!(gpu_vendor_label(&gpus, false), None);
        // Discreta aplicada mas sumiu da lista: desconhecido, sem chute.
        let so_boot = vec![PciGpu {
            vendor: 0x8086,
            device: 0xa7a0,
            boot_vga: true,
        }];
        assert_eq!(gpu_vendor_label(&so_boot, true), None);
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

    /// Híbrido Intel (boot_vga) + NVIDIA: escolhe a discreta.
    #[test]
    fn discrete_escolhida_no_hibrido() {
        let gpus = vec![
            PciGpu {
                vendor: 0x8086,
                device: 0xa7a0,
                boot_vga: true,
            },
            PciGpu {
                vendor: 0x10de,
                device: 0x2820,
                boot_vga: false,
            },
        ];
        assert_eq!(discrete_device_id(&gpus), Some(0x2820));
    }

    /// Só a integrada: nada a definir.
    #[test]
    fn sem_discreta_nao_define() {
        let gpus = vec![PciGpu {
            vendor: 0x8086,
            device: 0xa7a0,
            boot_vga: true,
        }];
        assert_eq!(discrete_device_id(&gpus), None);
        assert!(zed_device_env(true, None, &gpus).is_none());
    }

    /// O `ZED_DEVICE_ID` do usuário nunca é sobrescrito.
    #[test]
    fn usuario_manda() {
        let gpus = vec![
            PciGpu {
                vendor: 0x8086,
                device: 0xa7a0,
                boot_vga: true,
            },
            PciGpu {
                vendor: 0x10de,
                device: 0x2820,
                boot_vga: false,
            },
        ];
        assert!(zed_device_env(true, Some("0x1"), &gpus).is_none());
    }

    /// Com a preferência desligada, nada a definir.
    #[test]
    fn preferencia_desligada_nao_define() {
        let gpus = vec![
            PciGpu {
                vendor: 0x8086,
                device: 0xa7a0,
                boot_vga: true,
            },
            PciGpu {
                vendor: 0x10de,
                device: 0x2820,
                boot_vga: false,
            },
        ];
        assert!(zed_device_env(false, None, &gpus).is_none());
    }

    /// O sysfs tolera placa com arquivos ausentes.
    #[test]
    fn sysfs_tolera_arquivos_ausentes() {
        let dir = tempfile::tempdir().unwrap();
        let incompleta = dir.path().join("card0").join("device");
        std::fs::create_dir_all(&incompleta).unwrap();
        let gpus = read_sysfs_gpus(dir.path());
        assert!(gpus.is_empty(), " sysfs parcial: {gpus:?}");
    }

    /// O `ZED_DEVICE_ID` precisa de 4 dígitos hex (`parse_pci_id` do
    /// fornecedor exige): id curto sem zero à esquerda é ignorado.
    #[test]
    fn zed_device_id_tem_quatro_digitos() {
        let gpus = vec![
            PciGpu {
                vendor: 0x8086,
                device: 0xa7a0,
                boot_vga: true,
            },
            PciGpu {
                vendor: 0x1002,
                device: 0x0fe1,
                boot_vga: false,
            },
        ];
        assert_eq!(
            zed_device_env(true, None, &gpus),
            Some((ZED_DEVICE_ID_VAR, "0x0fe1".to_string()))
        );
        let gpus = vec![
            PciGpu {
                vendor: 0x8086,
                device: 0xa7a0,
                boot_vga: true,
            },
            PciGpu {
                vendor: 0x10de,
                device: 0x2820,
                boot_vga: false,
            },
        ];
        assert_eq!(
            zed_device_env(true, None, &gpus),
            Some((ZED_DEVICE_ID_VAR, "0x2820".to_string()))
        );
    }

    /// O retry só remove o que o app definiu: o `DRI_PRIME` que o
    /// usuário exportou nunca entra na lista.
    #[test]
    fn retry_remove_so_o_que_o_app_definiu() {
        let nada = AppliedGpuEnv {
            dri_prime: false,
            zed_device_id: false,
        };
        assert!(vars_to_unset(&nada).is_empty());
        assert!(!nada.any());
        let tudo = AppliedGpuEnv {
            dri_prime: true,
            zed_device_id: true,
        };
        assert_eq!(vars_to_unset(&tudo), vec![DRI_PRIME_VAR, ZED_DEVICE_ID_VAR]);
        assert!(tudo.any());
        let so_zed = AppliedGpuEnv {
            dri_prime: false,
            zed_device_id: true,
        };
        assert_eq!(vars_to_unset(&so_zed), vec![ZED_DEVICE_ID_VAR]);
        assert!(so_zed.any());
    }

    /// Conector (`card0-DP-1`) não é placa: só `card` + dígitos conta.
    #[test]
    fn sysfs_ignora_conector() {
        let dir = tempfile::tempdir().unwrap();
        for placa in ["card0", "card0-DP-1"] {
            let pasta = dir.path().join(placa).join("device");
            std::fs::create_dir_all(&pasta).unwrap();
            std::fs::write(pasta.join("vendor"), "0x10de\n").unwrap();
            std::fs::write(pasta.join("device"), "0x2820\n").unwrap();
            std::fs::write(pasta.join("boot_vga"), "0\n").unwrap();
        }
        let gpus = read_sysfs_gpus(dir.path());
        assert_eq!(gpus.len(), 1, "só card0 conta: {gpus:?}");
    }
}
