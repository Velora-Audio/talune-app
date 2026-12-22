use std::sync::Mutex;

use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

use super::commands::{self, FakePlayer};

const ITEM_MOSTRAR: &str = "mostrar";
const ITEM_ALTERNAR: &str = "alternar";
const ITEM_PROXIMA: &str = "proxima";
const ITEM_ANTERIOR: &str = "anterior";
const ITEM_SAIR: &str = "sair";
const DICA: &str = "Talune";

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum AcaoMenu {
    Mostrar,
    AlternarReproducao,
    Proxima,
    Anterior,
    Sair,
}

pub fn acao_do_item(id: &str) -> Option<AcaoMenu> {
    match id {
        ITEM_MOSTRAR => Some(AcaoMenu::Mostrar),
        ITEM_ALTERNAR => Some(AcaoMenu::AlternarReproducao),
        ITEM_PROXIMA => Some(AcaoMenu::Proxima),
        ITEM_ANTERIOR => Some(AcaoMenu::Anterior),
        ITEM_SAIR => Some(AcaoMenu::Sair),
        _ => None,
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Idioma {
    PtBr,
    En,
    Es,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Rotulos {
    pub mostrar: &'static str,
    pub alternar: &'static str,
    pub proxima: &'static str,
    pub anterior: &'static str,
    pub sair: &'static str,
}

pub fn rotulos(idioma: Idioma) -> Rotulos {
    match idioma {
        Idioma::PtBr => Rotulos {
            mostrar: "Mostrar Talune",
            alternar: "Tocar/Pausar",
            proxima: "Próxima",
            anterior: "Anterior",
            sair: "Sair",
        },
        Idioma::En => Rotulos {
            mostrar: "Show Talune",
            alternar: "Play/Pause",
            proxima: "Next",
            anterior: "Previous",
            sair: "Quit",
        },
        Idioma::Es => Rotulos {
            mostrar: "Mostrar Talune",
            alternar: "Reproducir/Pausar",
            proxima: "Siguiente",
            anterior: "Anterior",
            sair: "Salir",
        },
    }
}

#[cfg(any(not(windows), test))]
pub fn idioma_de_tag(tag: &str) -> Idioma {
    let base: String = tag
        .chars()
        .take_while(|caractere| !matches!(caractere, '.' | '-' | '_'))
        .collect();

    match base.to_ascii_lowercase().as_str() {
        "en" => Idioma::En,
        "es" => Idioma::Es,
        _ => Idioma::PtBr,
    }
}

#[cfg(windows)]
pub fn idioma_de_langid(langid: u16) -> Idioma {
    match langid & 0x03ff {
        0x09 => Idioma::En,
        0x0a => Idioma::Es,
        _ => Idioma::PtBr,
    }
}

#[cfg(windows)]
fn idioma_do_sistema() -> Idioma {
    idioma_de_langid(unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() })
}

#[cfg(not(windows))]
fn idioma_do_sistema() -> Idioma {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|nome| std::env::var(nome).ok())
        .find(|valor| !valor.is_empty())
        .map(|valor| idioma_de_tag(&valor))
        .unwrap_or(Idioma::PtBr)
}

pub fn montar(app: &AppHandle) -> tauri::Result<()> {
    let rotulos = rotulos(idioma_do_sistema());
    let mostrar = MenuItem::with_id(app, ITEM_MOSTRAR, rotulos.mostrar, true, None::<&str>)?;
    let alternar = MenuItem::with_id(app, ITEM_ALTERNAR, rotulos.alternar, true, None::<&str>)?;
    let proxima = MenuItem::with_id(app, ITEM_PROXIMA, rotulos.proxima, true, None::<&str>)?;
    let anterior = MenuItem::with_id(app, ITEM_ANTERIOR, rotulos.anterior, true, None::<&str>)?;
    let sair = MenuItem::with_id(app, ITEM_SAIR, rotulos.sair, true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&mostrar, &alternar, &proxima, &anterior, &sair])?;

    let mut construtor = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip(DICA)
        .show_menu_on_left_click(false);

    if let Some(icone) = app.default_window_icon() {
        construtor = construtor.icon(icone.clone());
    }

    construtor
        .on_menu_event(|app, evento| {
            if let Some(acao) = acao_do_item(evento.id().as_ref()) {
                executar(app, acao);
            }
        })
        .on_tray_icon_event(|tray, evento| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = evento
            {
                crate::reexibir_janela(tray.app_handle());
            }
        })
        .build(app)?;

    Ok(())
}

fn executar(app: &AppHandle, acao: AcaoMenu) {
    match acao {
        AcaoMenu::Mostrar => crate::reexibir_janela(app),
        AcaoMenu::Sair => app.exit(0),
        AcaoMenu::AlternarReproducao => {
            let app = app.clone();
            tauri::async_runtime::spawn(async move { alternar_reproducao(&app).await });
        }
        AcaoMenu::Proxima => {
            let app = app.clone();
            tauri::async_runtime::spawn(async move { passo(&app, Passo::Proxima).await });
        }
        AcaoMenu::Anterior => {
            let app = app.clone();
            tauri::async_runtime::spawn(async move { passo(&app, Passo::Anterior).await });
        }
    }
}

enum Passo {
    Proxima,
    Anterior,
}

async fn alternar_reproducao(app: &AppHandle) {
    let tocando = commands::queue_status(app.state::<Mutex<FakePlayer>>())
        .await
        .map(|status| status.is_playing)
        .unwrap_or(false);
    let estado = app.state::<Mutex<FakePlayer>>();
    let resultado = if tocando {
        commands::queue_pause(app.clone(), estado).await
    } else {
        commands::queue_play(app.clone(), estado, None, None).await
    };
    let _ = resultado;
}

async fn passo(app: &AppHandle, passo: Passo) {
    let estado = app.state::<Mutex<FakePlayer>>();
    let resultado = match passo {
        Passo::Proxima => commands::queue_next(app.clone(), estado).await,
        Passo::Anterior => commands::queue_previous(app.clone(), estado).await,
    };
    let _ = resultado;
}

#[cfg(test)]
mod tests {
    use super::{acao_do_item, idioma_de_tag, rotulos, AcaoMenu, Idioma};

    #[test]
    fn cada_item_do_menu_mapeia_uma_acao() {
        assert_eq!(acao_do_item("mostrar"), Some(AcaoMenu::Mostrar));
        assert_eq!(acao_do_item("alternar"), Some(AcaoMenu::AlternarReproducao));
        assert_eq!(acao_do_item("proxima"), Some(AcaoMenu::Proxima));
        assert_eq!(acao_do_item("anterior"), Some(AcaoMenu::Anterior));
        assert_eq!(acao_do_item("sair"), Some(AcaoMenu::Sair));
    }

    #[test]
    fn item_desconhecido_nao_vira_acao() {
        assert_eq!(acao_do_item(""), None);
        assert_eq!(acao_do_item("talune"), None);
        assert_eq!(acao_do_item("SAIR"), None);
    }

    #[test]
    fn rotulos_pt_br_sao_o_padrao() {
        let padrao = rotulos(Idioma::PtBr);

        assert_eq!(padrao.mostrar, "Mostrar Talune");
        assert_eq!(padrao.alternar, "Tocar/Pausar");
        assert_eq!(padrao.proxima, "Próxima");
        assert_eq!(padrao.anterior, "Anterior");
        assert_eq!(padrao.sair, "Sair");
    }

    #[test]
    fn rotulos_seguem_o_idioma() {
        assert_eq!(rotulos(Idioma::En).sair, "Quit");
        assert_eq!(rotulos(Idioma::Es).sair, "Salir");
        assert_ne!(rotulos(Idioma::En), rotulos(Idioma::Es));
    }

    #[test]
    fn tag_de_idioma_le_a_base() {
        assert_eq!(idioma_de_tag("pt_BR.UTF-8"), Idioma::PtBr);
        assert_eq!(idioma_de_tag("pt-BR"), Idioma::PtBr);
        assert_eq!(idioma_de_tag("en-US"), Idioma::En);
        assert_eq!(idioma_de_tag("en_GB.UTF-8"), Idioma::En);
        assert_eq!(idioma_de_tag("es_ES.UTF-8"), Idioma::Es);
    }

    #[test]
    fn tag_sem_lingua_conhecida_cai_no_pt_br() {
        assert_eq!(idioma_de_tag(""), Idioma::PtBr);
        assert_eq!(idioma_de_tag("C"), Idioma::PtBr);
        assert_eq!(idioma_de_tag("de_DE.UTF-8"), Idioma::PtBr);
    }

    #[cfg(windows)]
    #[test]
    fn langid_do_windows_le_a_lingua_primaria() {
        assert_eq!(super::idioma_de_langid(0x0409), Idioma::En);
        assert_eq!(super::idioma_de_langid(0x080a), Idioma::Es);
        assert_eq!(super::idioma_de_langid(0x0416), Idioma::PtBr);
        assert_eq!(super::idioma_de_langid(0x0407), Idioma::PtBr);
    }
}
