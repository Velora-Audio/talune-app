//! Bandeja do sistema (P21): ícone + menu nativo via `gpui-tray` pinado.
//!
//! O menu deriva de [`crate::globalmenu::montar`] (mesmo estado do menu
//! global do Plasma): a shell espelha o estado a cada frame no global
//! [`EspelhoBandeja`] e o menu daqui lê esse espelho. Os rótulos vêm do
//! [`crate::i18n`] (a `montar` fala só pt-BR). `instalar()` registra as
//! ações, cria a bandeja e a guarda num global (ela morre com o app).

use std::sync::Arc;

use gpui_tray::{Icon, Tray};

use crate::globalmenu::EstadoMenuGlobal;
use crate::i18n::RailStrings;

gpui_kit::actions!(
    bandeja,
    [
        AbrirJanela,
        AlternarReproducao,
        Proxima,
        Anterior,
        SairDoApp
    ]
);

/// Ação da bandeja num formato puro (testável sem GPUI): o estado do
/// menu global vira uma destas, com rótulo i18n e habilitado ou não.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AcaoBandeja {
    AbrirJanela,
    AlternarReproducao,
    Proxima,
    Anterior,
    SairDoApp,
}

/// Um item do menu da bandeja: ação, rótulo visível e se está clicável.
pub struct ItemBandeja {
    pub acao: AcaoBandeja,
    pub rotulo: &'static str,
    pub habilitado: bool,
}

/// Os itens do menu da bandeja para o `estado`: abrir, o transporte da
/// seção Reprodução de `montar` (Tocar/Pausar conforme `tocando`, só com
/// faixa) e sair. Rótulos i18n; transporte sem faixa é omitido (item
/// desabilitado vira linha vazia no SNI do Plasma).
pub fn itens_menu_bandeja(estado: &EstadoMenuGlobal, st: &RailStrings) -> Vec<ItemBandeja> {
    use crate::globalmenu::{AcaoMenuGlobal as G, acao_de, montar};

    let mut itens = vec![ItemBandeja {
        acao: AcaoBandeja::AbrirJanela,
        rotulo: st.tray_abrir,
        habilitado: true,
    }];
    for secao in montar(estado) {
        for item in &secao.children {
            // gpui-tray 0.3.0 não emite `visible` no dbusmenu e o Plasma
            // desenha o desabilitado como linha vazia: omite em vez disso.
            if !item.enabled {
                continue;
            }
            let acao = match acao_de(item.id) {
                Some(G::AlternarReproducao) => AcaoBandeja::AlternarReproducao,
                Some(G::Proxima) => AcaoBandeja::Proxima,
                Some(G::Anterior) => AcaoBandeja::Anterior,
                _ => continue,
            };
            let rotulo = match acao {
                AcaoBandeja::AlternarReproducao if estado.tocando => st.tray_pausar,
                AcaoBandeja::AlternarReproducao => st.tray_tocar,
                AcaoBandeja::Proxima => st.tray_proxima,
                AcaoBandeja::Anterior => st.tray_anterior,
                _ => continue,
            };
            itens.push(ItemBandeja {
                acao,
                rotulo,
                habilitado: item.enabled,
            });
        }
    }
    itens.push(ItemBandeja {
        acao: AcaoBandeja::SairDoApp,
        rotulo: st.tray_sair,
        habilitado: true,
    });
    itens
}

/// Espelho do estado visível pela bandeja: a shell o atualiza a cada
/// frame e o menu nativo o lê ao (re)construir.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct EspelhoBandeja {
    pub estado: EstadoMenuGlobal,
    pub strings: RailStrings,
}

impl Default for EspelhoBandeja {
    fn default() -> Self {
        Self {
            estado: EstadoMenuGlobal::default(),
            strings: crate::i18n::rail(crate::settings::Locale::default()),
        }
    }
}

impl gpui_kit::Global for EspelhoBandeja {}

/// Alça da janela principal, para a bandeja reativar sem reabrir.
pub struct JanelaPrincipal(pub gpui_kit::AnyWindowHandle);

impl gpui_kit::Global for JanelaPrincipal {}

/// Alça fraca da shell: some junto com a janela (sem segurar a shell
/// viva) e as ações de transporte a ignoram quando ela já caiu.
pub struct AlcaShell(pub gpui_kit::WeakEntity<crate::shell::Shell>);

impl gpui_kit::Global for AlcaShell {}

struct Bandeja(Tray);

impl gpui_kit::Global for Bandeja {}

/// Roda `f` na shell da janela principal, se ela ainda existe. A alça
/// fraca some quando a janela fecha de verdade: nesse caso não há o que
/// controlar e a ação é ignorada.
fn com_shell(
    cx: &mut gpui_kit::App,
    f: impl FnOnce(&mut crate::shell::Shell, &mut gpui_kit::Context<crate::shell::Shell>),
) {
    let alca = cx.try_global::<AlcaShell>().map(|alca| alca.0.clone());
    if let Some(alca) = alca {
        let _ = alca.update(cx, |shell, cx| {
            f(shell, cx);
        });
    }
}

fn item_gpui(item: &ItemBandeja) -> gpui_kit::MenuItem {
    let base = match item.acao {
        AcaoBandeja::AbrirJanela => gpui_kit::MenuItem::action(item.rotulo, AbrirJanela),
        AcaoBandeja::AlternarReproducao => {
            gpui_kit::MenuItem::action(item.rotulo, AlternarReproducao)
        }
        AcaoBandeja::Proxima => gpui_kit::MenuItem::action(item.rotulo, Proxima),
        AcaoBandeja::Anterior => gpui_kit::MenuItem::action(item.rotulo, Anterior),
        AcaoBandeja::SairDoApp => gpui_kit::MenuItem::action(item.rotulo, SairDoApp),
    };
    base.disabled(!item.habilitado)
}

/// A faixa do menu a que o item pertence: abrir, transporte, sair.
/// O separador cai na fronteira entre faixas, sem depender da posição.
fn faixa(acao: AcaoBandeja) -> u8 {
    match acao {
        AcaoBandeja::AbrirJanela => 0,
        AcaoBandeja::SairDoApp => 2,
        _ => 1,
    }
}

/// O menu nativo a partir do espelho: abrir, separador, transporte,
/// separador, sair.
fn construir_menu(cx: &mut gpui_kit::App) -> Vec<gpui_kit::MenuItem> {
    let espelho = cx
        .try_global::<EspelhoBandeja>()
        .copied()
        .unwrap_or_default();
    let mut menu = Vec::new();
    let mut anterior = None;
    for item in itens_menu_bandeja(&espelho.estado, &espelho.strings).iter() {
        let atual = faixa(item.acao);
        if anterior.is_some_and(|faixa_anterior| faixa_anterior != atual) {
            menu.push(gpui_kit::MenuItem::separator());
        }
        anterior = Some(atual);
        menu.push(item_gpui(item));
    }
    menu
}

/// Reaplica o menu nativo a partir do espelho. O `builder().menu()` só
/// constrói no instalar (`about_to_show` não reconstrói), então a shell
/// chama isto toda vez que o espelho muda. Sem bandeja instalada, não faz nada.
pub fn refrescar_menu(cx: &mut gpui_kit::App) {
    let bandeja = cx.try_global::<Bandeja>().map(|b| b.0.clone());
    if let Some(bandeja) = bandeja {
        let _ = bandeja.refresh_menu(cx);
    }
}

/// A bandeja instalou com sucesso? Sem ela, prender a saída (`Explicit`)
/// deixaria o app sem escape: ninguém encerraria.
pub(crate) fn instalada(cx: &mut gpui_kit::App) -> bool {
    cx.try_global::<Bandeja>().is_some()
}

/// Lado do ícone da bandeja em pixels (o mesmo do disco de reserva).
const LADO_BANDEJA: u32 = 32;

/// Os dois SVGs simplificados da bandeja embutidos: o glifo claro
/// (`tray-light.svg`, para bandeja escura) e o escuro (`tray-dark.svg`,
/// para bandeja clara), ambos derivados de `assets/icons/simbolo.svg`.
#[derive(rust_embed::RustEmbed)]
#[folder = "assets/icons"]
#[include = "tray-*.svg"]
struct ArquivosBandeja;

/// Nome do arquivo do glifo para o tema: bandeja escura (`dark`) pede o
/// glifo claro; bandeja clara pede o escuro.
fn nome_svg_bandeja(dark: bool) -> &'static str {
    if dark {
        "tray-light.svg"
    } else {
        "tray-dark.svg"
    }
}

/// Rasteriza um SVG embutido num `Icon` de 32x32 via `SvgRenderer` do
/// GPUI (sem `cx`: renderer próprio sobre os assets do app). Os bytes do
/// GPUI são BGRA; o backend nativo recebe RGBA.
fn icone_do_svg(bytes: &[u8]) -> gpui_tray::Result<Icon> {
    let renderer = gpui_kit::SvgRenderer::new(Arc::new(crate::theme::AppAssets));
    let parsed = renderer
        .parse_svg(bytes)
        .map_err(|erro| gpui_tray::Error::InvalidIcon(format!("{erro:?}")))?;
    let lado = gpui_kit::DevicePixels(LADO_BANDEJA as i32);
    let rendered = renderer
        .render_parsed(
            &parsed,
            gpui_kit::SvgSize::ExactSize(gpui_kit::Size::new(lado, lado)),
        )
        .map_err(|erro| gpui_tray::Error::InvalidIcon(format!("{erro:?}")))?;
    let mut rgba = rendered
        .as_bytes(0)
        .ok_or_else(|| gpui_tray::Error::InvalidIcon("SVG sem frames".into()))?
        .to_vec();
    for pixel in rgba.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let tamanho = rendered.size(0);
    Icon::from_rgba(
        rgba,
        tamanho.width.0.max(0) as u32,
        tamanho.height.0.max(0) as u32,
    )
    .build()
}

/// Ícone da bandeja para o tema: `dark` = bandeja escura, glifo claro.
/// Se o SVG escolhido faltar ou não rasterizar, usa o outro; se os dois
/// falharem, o disco da marca — nunca sem ícone.
pub fn icone_bandeja(dark: bool) -> Icon {
    let svg = |dark: bool| -> gpui_tray::Result<Icon> {
        let nome = nome_svg_bandeja(dark);
        let arquivo = ArquivosBandeja::get(nome)
            .ok_or_else(|| gpui_tray::Error::InvalidIcon(format!("sem {nome}")))?;
        icone_do_svg(&arquivo.data)
    };
    svg(dark)
        .or_else(|_| svg(!dark))
        .unwrap_or_else(|_| icone_disco())
}

/// A bandeja é escura? Vale o `NativeSnapshot.dark` do tema nativo
/// (P20); sem o global, o `appearance` do GPUI decide.
fn bandeja_escura(cx: &gpui_kit::App) -> bool {
    match cx.try_global::<crate::theme::NativeTheme>() {
        Some(tema) => tema.snapshot.dark,
        None => matches!(
            cx.window_appearance(),
            gpui_kit::WindowAppearance::Dark | gpui_kit::WindowAppearance::VibrantDark
        ),
    }
}

/// Ícone 32x32 de reserva: disco cheio na cor de destaque da marca (o
/// mesmo `color::ACCENT` do tema; fundo transparente).
fn icone_disco() -> Icon {
    let marca = crate::theme::tokens::color::ACCENT;
    let (r, g, b, a) = (
        ((marca >> 24) & 0xFF) as u8,
        ((marca >> 16) & 0xFF) as u8,
        ((marca >> 8) & 0xFF) as u8,
        (marca & 0xFF) as u8,
    );
    let centro = (f64::from(LADO_BANDEJA) - 1.0) / 2.0;
    let raio = f64::from(LADO_BANDEJA) / 2.0 - 3.0;
    let mut rgba = vec![0_u8; (LADO_BANDEJA * LADO_BANDEJA * 4) as usize];
    for y in 0..LADO_BANDEJA {
        for x in 0..LADO_BANDEJA {
            let dx = f64::from(x) - centro;
            let dy = f64::from(y) - centro;
            if dx * dx + dy * dy <= raio * raio {
                let base = ((y * LADO_BANDEJA + x) * 4) as usize;
                rgba[base..base + 4].copy_from_slice(&[r, g, b, a]);
            }
        }
    }
    // Lado e buffer têm sempre o tamanho certo: o disco nunca falha.
    Icon::from_rgba(rgba, LADO_BANDEJA, LADO_BANDEJA)
        .build()
        .expect("disco 32x32 válido")
}

/// Liga a bandeja: espelho inicial, as cinco ações e o ícone com o menu.
/// A `params` volta em `AbrirJanela` (reabre a janela se ela fechou).
pub fn instalar(cx: &mut gpui_kit::App, params: crate::ParamsJanela) -> gpui_tray::Result<()> {
    cx.set_global(EspelhoBandeja::default());
    cx.on_action(move |_: &AbrirJanela, cx: &mut gpui_kit::App| {
        crate::mostrar_janela(cx, &params);
    });
    cx.on_action(|_: &AlternarReproducao, cx: &mut gpui_kit::App| {
        com_shell(cx, |shell, cx| {
            shell.acao_bandeja(AcaoBandeja::AlternarReproducao, cx);
        });
    });
    cx.on_action(|_: &Proxima, cx: &mut gpui_kit::App| {
        com_shell(cx, |shell, cx| {
            shell.acao_bandeja(AcaoBandeja::Proxima, cx);
        });
    });
    cx.on_action(|_: &Anterior, cx: &mut gpui_kit::App| {
        com_shell(cx, |shell, cx| {
            shell.acao_bandeja(AcaoBandeja::Anterior, cx);
        });
    });
    cx.on_action(|_: &SairDoApp, cx: &mut gpui_kit::App| {
        let bandeja = cx.try_global::<Bandeja>().map(|bandeja| bandeja.0.clone());
        if let Some(bandeja) = bandeja {
            let _ = bandeja.close(cx);
        }
        cx.quit();
    });
    let bandeja = Tray::builder()
        .icon(icone_bandeja(bandeja_escura(cx)))
        .tooltip("Talune")
        .menu(construir_menu)
        .build(cx)?;
    cx.set_global(Bandeja(bandeja));
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::globalmenu::EstadoMenuGlobal;
    use crate::i18n;
    use crate::settings::Locale;

    use super::{AcaoBandeja, ArquivosBandeja, icone_bandeja, itens_menu_bandeja};

    #[test]
    fn menu_bandeja_reflete_estado() {
        let st = i18n::rail(Locale::PtBr);

        // Tocando com faixa: Pausar e o transporte habilitados.
        let tocando = EstadoMenuGlobal {
            logada: true,
            tocando: true,
            tem_faixa: true,
            recolhida: false,
        };
        let itens = itens_menu_bandeja(&tocando, &st);
        let rotulos: Vec<&str> = itens.iter().map(|i| i.rotulo).collect();
        assert_eq!(
            rotulos,
            vec!["Abrir janela", "Pausar", "Próxima", "Anterior", "Sair"]
        );
        assert!(itens.iter().all(|i| i.habilitado));
        assert_eq!(
            itens.iter().map(|i| i.acao).collect::<Vec<_>>(),
            vec![
                AcaoBandeja::AbrirJanela,
                AcaoBandeja::AlternarReproducao,
                AcaoBandeja::Proxima,
                AcaoBandeja::Anterior,
                AcaoBandeja::SairDoApp,
            ]
        );

        // Parado com faixa: o rótulo vira Tocar, segue habilitado.
        let parado = EstadoMenuGlobal {
            tocando: false,
            ..tocando
        };
        let itens = itens_menu_bandeja(&parado, &st);
        let rotulos: Vec<&str> = itens.iter().map(|i| i.rotulo).collect();
        assert_eq!(
            rotulos,
            vec!["Abrir janela", "Tocar", "Próxima", "Anterior", "Sair"]
        );
        assert!(itens.iter().all(|i| i.habilitado));

        // Sem faixa: transporte omitido (desabilitado vira linha vazia
        // no SNI do Plasma); abrir e sair continuam, tudo habilitado.
        let vazia = EstadoMenuGlobal {
            tocando: false,
            tem_faixa: false,
            ..tocando
        };
        let itens = itens_menu_bandeja(&vazia, &st);
        let rotulos: Vec<&str> = itens.iter().map(|i| i.rotulo).collect();
        assert_eq!(rotulos, vec!["Abrir janela", "Sair"]);
        assert!(itens.iter().all(|i| i.habilitado));
    }

    #[test]
    fn icone_bandeja_tem_light_e_dark() {
        let light = ArquivosBandeja::get("tray-light.svg").expect("tray-light.svg embarcado");
        let dark = ArquivosBandeja::get("tray-dark.svg").expect("tray-dark.svg embarcado");
        assert_ne!(light.data, dark.data);

        let renderer = gpui_kit::SvgRenderer::new(std::sync::Arc::new(crate::theme::AppAssets));
        for bytes in [&light.data, &dark.data] {
            let bytes: &[u8] = bytes;
            assert!(String::from_utf8_lossy(bytes).contains("<svg"));
            renderer.parse_svg(bytes).expect("SVG válido");
        }

        assert_ne!(icone_bandeja(true), icone_bandeja(false));
        assert_eq!(icone_bandeja(true), icone_bandeja(true));
    }
}
