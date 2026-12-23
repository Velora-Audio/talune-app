//! Menu Global do Plasma via DBusMenu (`com.canonical.dbusmenu`):
//! exporta o menu do app (Sessão / Ir para / Reprodução / Ver, como
//! no menu-app do bkp) e registra no registrador do Plasma para
//! aparecer no applet de Menu Global do painel. Sem sessão D-Bus
//! (ou sem registrador), sai em silêncio.

#[cfg(target_os = "linux")]
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[cfg(target_os = "linux")]
use dbus::arg::{RefArg, Variant};
#[cfg(target_os = "linux")]
use dbus::ffidisp::Connection;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct EstadoMenuGlobal {
    pub logada: bool,
    pub tocando: bool,
    pub tem_faixa: bool,
    pub recolhida: bool,
}

#[derive(Clone)]
pub enum AcaoMenuGlobal {
    Entrar,
    Sair,
    IrPara(&'static str),
    AlternarReproducao,
    Proxima,
    Anterior,
    AlternarBarraLateral,
}

#[cfg(target_os = "linux")]
type VarianteMenu = Variant<Box<dyn RefArg>>;

#[cfg(target_os = "linux")]
type PropsMenu = HashMap<String, VarianteMenu>;

#[cfg(target_os = "linux")]
type FilhosMenu = Vec<(i32, PropsMenu)>;

#[cfg(target_os = "linux")]
type EntradasGrupoMenu = Vec<(String, VarianteMenu)>;

#[cfg(target_os = "linux")]
type GrupoPropsMenu = HashMap<i32, EntradasGrupoMenu>;

#[cfg(target_os = "linux")]
const BUS_NAME: &str = "com.talune.client";
#[cfg(target_os = "linux")]
const OBJECT_PATH: &str = "/com/talune/client/AppMenu";
#[cfg(target_os = "linux")]
const REVISION: u32 = 4;

pub(crate) struct ItemMenu {
    pub(crate) id: i32,
    pub(crate) label: String,
    pub(crate) enabled: bool,
    pub(crate) checked: Option<bool>,
    pub(crate) children: Vec<ItemMenu>,
}

fn item(id: i32, label: &str, enabled: bool) -> ItemMenu {
    ItemMenu {
        id,
        label: label.to_string(),
        enabled,
        checked: None,
        children: Vec::new(),
    }
}

pub(crate) fn montar(e: &EstadoMenuGlobal) -> Vec<ItemMenu> {
    let mut ver = item(
        41,
        if e.recolhida {
            "Expandir barra lateral"
        } else {
            "Recolher barra lateral"
        },
        true,
    );
    ver.checked = Some(e.recolhida);
    vec![
        ItemMenu {
            children: vec![
                item(11, "Entrar com TIDAL", !e.logada),
                item(12, "Sair", e.logada),
            ],
            ..item(1, "Sessão", true)
        },
        ItemMenu {
            children: vec![
                item(21, "Música", true),
                item(22, "Explorar", true),
                item(23, "Feed", true),
                item(24, "Biblioteca", true),
                item(25, "Ajustes", true),
            ],
            ..item(2, "Ir para", true)
        },
        ItemMenu {
            children: vec![
                item(31, if e.tocando { "Pausar" } else { "Tocar" }, e.tem_faixa),
                item(32, "Próxima", e.tem_faixa),
                item(33, "Anterior", e.tem_faixa),
            ],
            ..item(3, "Reprodução", true)
        },
        ItemMenu {
            children: vec![ver],
            ..item(4, "Ver", true)
        },
    ]
}

#[cfg(target_os = "linux")]
fn var<T: RefArg + 'static>(v: T) -> Variant<Box<dyn RefArg>> {
    Variant(Box::new(v))
}

#[cfg(target_os = "linux")]
fn props(it: &ItemMenu, depth: i32) -> HashMap<String, Variant<Box<dyn RefArg>>> {
    let mut p: HashMap<String, Variant<Box<dyn RefArg>>> = HashMap::new();
    p.insert("label".into(), var(it.label.clone()));
    p.insert("enabled".into(), var(it.enabled));
    p.insert("visible".into(), var(true));
    if let Some(c) = it.checked {
        p.insert("toggle-type".into(), var("checkbox".to_string()));
        p.insert("toggle-state".into(), var(if c { 1i32 } else { 0i32 }));
    }
    if !it.children.is_empty() {
        p.insert("children-display".into(), var("submenu".to_string()));
        if depth != 0 {
            let prox = if depth < 0 { -1 } else { depth - 1 };
            let filhos: FilhosMenu = it.children.iter().map(|c| (c.id, props(c, prox))).collect();
            p.insert("children".into(), var(filhos));
        }
    }
    p
}

#[cfg(target_os = "linux")]
fn achar(itens: &[ItemMenu], id: i32) -> Option<&ItemMenu> {
    for it in itens {
        if it.id == id {
            return Some(it);
        }
        if let Some(f) = achar(&it.children, id) {
            return Some(f);
        }
    }
    None
}

#[cfg(target_os = "linux")]
fn layout(estado: &EstadoMenuGlobal, parent: i32, depth: i32) -> FilhosMenu {
    let roots = montar(estado);
    if parent == 0 {
        return roots.iter().map(|r| (r.id, props(r, depth))).collect();
    }
    match achar(&roots, parent) {
        Some(it) => vec![(it.id, props(it, depth))],
        None => Vec::new(),
    }
}

pub(crate) fn acao_de(id: i32) -> Option<AcaoMenuGlobal> {
    Some(match id {
        11 => AcaoMenuGlobal::Entrar,
        12 => AcaoMenuGlobal::Sair,
        21 => AcaoMenuGlobal::IrPara("/"),
        22 => AcaoMenuGlobal::IrPara("/explore"),
        23 => AcaoMenuGlobal::IrPara("/feed"),
        24 => AcaoMenuGlobal::IrPara("/library"),
        25 => AcaoMenuGlobal::IrPara("/settings"),
        31 => AcaoMenuGlobal::AlternarReproducao,
        32 => AcaoMenuGlobal::Proxima,
        33 => AcaoMenuGlobal::Anterior,
        41 => AcaoMenuGlobal::AlternarBarraLateral,
        _ => return None,
    })
}

fn estado_de(estado: &Arc<Mutex<EstadoMenuGlobal>>) -> EstadoMenuGlobal {
    match estado.lock() {
        Ok(g) => *g,
        Err(p) => *p.into_inner(),
    }
}

#[cfg(target_os = "linux")]
pub fn iniciar(estado: Arc<Mutex<EstadoMenuGlobal>>, tx: async_channel::Sender<AcaoMenuGlobal>) {
    std::thread::spawn(move || {
        if let Err(e) = rodar(estado, tx) {
            log::warn!(target: "talune_app::perf", "menu global indisponivel: {e}");
        }
    });
}

#[cfg(target_os = "linux")]
fn rodar(
    estado: Arc<Mutex<EstadoMenuGlobal>>,
    tx: async_channel::Sender<AcaoMenuGlobal>,
) -> Result<(), Box<dyn std::error::Error>> {
    let conn = Connection::new_session()?;
    match conn.register_name(BUS_NAME, 3) {
        Ok(reply) => {
            log::info!(target: "talune_app::perf", "menu global: nome {BUS_NAME} -> {reply:?}")
        }
        Err(e) => {
            log::warn!(target: "talune_app::perf", "menu global: nome {BUS_NAME} recusado: {e}")
        }
    }
    conn.register_object_path(OBJECT_PATH)?;
    log::info!(target: "talune_app::perf", "menu global: objeto registrado");
    let _ = conn.send_with_reply_and_block(
        dbus::Message::new_method_call(
            "com.canonical.AppMenu.Registrar",
            "/com/canonical/AppMenuRegistrar",
            "com.canonical.AppMenu.Registrar",
            "RegisterWindow",
        )?
        .append2(BUS_NAME, OBJECT_PATH),
        1000,
    );
    log::info!(target: "talune_app::perf", "menu global: registrados no barramento, aguardando chamadas");
    loop {
        for msg in conn.incoming(1000) {
            if let Some(resposta) = responder(&estado, &tx, &msg) {
                let _ = conn.send(resposta);
            }
        }
    }
}

#[cfg(target_os = "linux")]
fn responder(
    estado: &Arc<Mutex<EstadoMenuGlobal>>,
    tx: &async_channel::Sender<AcaoMenuGlobal>,
    msg: &dbus::Message,
) -> Option<dbus::Message> {
    if msg.msg_type() != dbus::MessageType::MethodCall || msg.path().as_deref() != Some(OBJECT_PATH)
    {
        return None;
    }
    let erro = |nome: &str| {
        Some(msg.error(
            &dbus::strings::ErrorName::new("org.freedesktop.DBus.Error.Failed").unwrap(),
            &std::ffi::CString::new(nome).unwrap(),
        ))
    };
    let iface_w = msg.interface();
    let membro_w = msg.member();
    let iface = iface_w.as_deref().unwrap_or("");
    let membro = membro_w.as_deref().unwrap_or("");
    match (iface, membro) {
        ("com.canonical.dbusmenu", "GetLayout") => {
            let Ok((parent, depth)) = msg.read2::<i32, i32>() else {
                return erro("argumentos invalidos");
            };
            let lay = layout(&estado_de(estado), parent, depth);
            Some(msg.method_return().append1(REVISION).append1(lay))
        }
        ("com.canonical.dbusmenu", "GetGroupProperties") => {
            let Ok((ids, nomes)) = msg.read2::<Vec<i32>, Vec<String>>() else {
                return erro("argumentos invalidos");
            };
            let roots = montar(&estado_de(estado));
            let mut out: GrupoPropsMenu = HashMap::new();
            for id in ids {
                if let Some(it) = achar(&roots, id) {
                    let p = props(it, 0);
                    out.insert(
                        id,
                        p.into_iter()
                            .filter(|(k, _)| nomes.is_empty() || nomes.iter().any(|n| n == k))
                            .collect(),
                    );
                }
            }
            Some(msg.method_return().append1(out))
        }
        ("com.canonical.dbusmenu", "AboutToShow") => Some(msg.method_return().append1(false)),
        ("com.canonical.dbusmenu", "Event") => {
            if let Ok((id, evento)) = msg.read2::<i32, String>()
                && evento == "clicked"
                && let Some(acao) = acao_de(id)
            {
                let _ = tx.try_send(acao);
            }
            Some(msg.method_return())
        }
        ("org.freedesktop.DBus.Properties", "Get") => {
            let Ok((_iface, prop)) = msg.read2::<String, String>() else {
                return erro("argumentos invalidos");
            };
            let valor: Variant<Box<dyn RefArg>> = match prop.as_str() {
                "Version" => var(REVISION),
                "TextDirection" => var("ltr".to_string()),
                "Status" => var("normal".to_string()),
                _ => return erro("propriedade desconhecida"),
            };
            Some(msg.method_return().append1(valor))
        }
        ("org.freedesktop.DBus.Properties", "GetAll") => {
            let mut tudo: HashMap<String, Variant<Box<dyn RefArg>>> = HashMap::new();
            tudo.insert("Version".into(), var(REVISION));
            tudo.insert("TextDirection".into(), var("ltr".to_string()));
            tudo.insert("Status".into(), var("normal".to_string()));
            Some(msg.method_return().append1(tudo))
        }
        ("org.freedesktop.DBus.Introspectable", "Introspect") => {
            Some(msg.method_return().append1(INTROSPECT.to_string()))
        }
        _ => erro("metodo desconhecido"),
    }
}

#[cfg(target_os = "linux")]
const INTROSPECT: &str = r#"<node name="/com/talune/client/AppMenu"><interface name="com.canonical.dbusmenu"><method name="GetLayout"><arg type="i" name="parentId" direction="in"/><arg type="i" name="recursionDepth" direction="in"/><arg type="as" name="propertyNames" direction="in"/><arg type="u" name="revision" direction="out"/><arg type="a(ia{sv})" name="layout" direction="out"/></method><method name="GetGroupProperties"><arg type="ai" name="ids" direction="in"/><arg type="as" name="propertyNames" direction="in"/><arg type="aia{sa{sv}}" name="properties" direction="out"/></method><method name="AboutToShow"><arg type="i" name="id" direction="in"/><arg type="b" name="updated" direction="out"/></method><method name="Event"><arg type="i" name="id" direction="in"/><arg type="s" name="eventId" direction="in"/><arg type="v" name="data" direction="in"/><arg type="u" name="timestamp" direction="in"/></method><property type="u" name="Version" access="read"/><property type="s" name="TextDirection" access="read"/><property type="s" name="Status" access="read"/></interface><interface name="org.freedesktop.DBus.Introspectable"><method name="Introspect"><arg type="s" name="xml" direction="out"/></method></interface><interface name="org.freedesktop.DBus.Properties"><method name="Get"><arg type="s" name="interface" direction="in"/><arg type="s" name="property" direction="in"/><arg type="v" name="value" direction="out"/></method><method name="GetAll"><arg type="s" name="interface" direction="in"/><arg type="a{sv}" name="properties" direction="out"/></method></interface></node>"#;

#[cfg(test)]
mod testes {
    use super::*;

    // Acha o `enabled` de um item pelo id, descendo nos filhos.
    fn habilitado(itens: &[ItemMenu], id: i32) -> Option<bool> {
        for it in itens {
            if it.id == id {
                return Some(it.enabled);
            }
            if let Some(v) = habilitado(&it.children, id) {
                return Some(v);
            }
        }
        None
    }

    #[test]
    fn entrar_habilitado_so_deslogado_e_sair_so_logado() {
        let fora = montar(&EstadoMenuGlobal::default());
        assert_eq!(habilitado(&fora, 11), Some(true));
        assert_eq!(habilitado(&fora, 12), Some(false));

        let dentro = montar(&EstadoMenuGlobal {
            logada: true,
            ..EstadoMenuGlobal::default()
        });
        assert_eq!(habilitado(&dentro, 11), Some(false));
        assert_eq!(habilitado(&dentro, 12), Some(true));
    }
}
