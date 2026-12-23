//! Bandeja do sistema (P21): ícone + menu nativo via `gpui-tray` pinado.
//!
//! O menu deriva de [`crate::globalmenu::montar`] (mesmo estado do menu
//! global do Plasma): a shell espelha o estado a cada frame no global
//! [`EspelhoBandeja`] e o menu daqui lê esse espelho. Os rótulos vêm do
//! [`crate::i18n`] (a `montar` fala só pt-BR). `instalar()` registra as
//! ações, cria a bandeja e a guarda num global (ela morre com o app).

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
/// faixa) e sair. Rótulos i18n; habilitado espelha o `montar`.
pub fn itens_menu_bandeja(estado: &EstadoMenuGlobal, st: &RailStrings) -> Vec<ItemBandeja> {
    use crate::globalmenu::{AcaoMenuGlobal as G, acao_de, montar};

    let mut itens = vec![ItemBandeja {
        acao: AcaoBandeja::AbrirJanela,
        rotulo: st.tray_abrir,
        habilitado: true,
    }];
    for secao in montar(estado) {
        for item in &secao.children {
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

/// Ícone 32x32: disco cheio na cor de destaque da marca (o mesmo
/// `color::ACCENT` do tema; fundo transparente).
fn icone() -> gpui_tray::Result<Icon> {
    const LADO: u32 = 32;
    let marca = crate::theme::tokens::color::ACCENT;
    let (r, g, b, a) = (
        ((marca >> 24) & 0xFF) as u8,
        ((marca >> 16) & 0xFF) as u8,
        ((marca >> 8) & 0xFF) as u8,
        (marca & 0xFF) as u8,
    );
    let centro = (f64::from(LADO) - 1.0) / 2.0;
    let raio = f64::from(LADO) / 2.0 - 3.0;
    let mut rgba = vec![0_u8; (LADO * LADO * 4) as usize];
    for y in 0..LADO {
        for x in 0..LADO {
            let dx = f64::from(x) - centro;
            let dy = f64::from(y) - centro;
            if dx * dx + dy * dy <= raio * raio {
                let base = ((y * LADO + x) * 4) as usize;
                rgba[base..base + 4].copy_from_slice(&[r, g, b, a]);
            }
        }
    }
    Icon::from_rgba(rgba, LADO, LADO).build()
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
        .icon(icone()?)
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

    use super::{AcaoBandeja, itens_menu_bandeja};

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

        // Sem faixa: transporte desabilitado; abrir e sair continuam.
        let vazia = EstadoMenuGlobal {
            tocando: false,
            tem_faixa: false,
            ..tocando
        };
        let itens = itens_menu_bandeja(&vazia, &st);
        let habilitados: Vec<bool> = itens.iter().map(|i| i.habilitado).collect();
        assert_eq!(habilitados, vec![true, false, false, false, true]);
        assert_eq!(itens[1].rotulo, "Tocar");
    }
}
