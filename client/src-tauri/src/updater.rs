use std::sync::Mutex;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Error as ErroAtualizador, Update, UpdaterExt};

use super::commands::FakePlayer;
use super::engine::{self, EngineError};

pub const EVENTO: &str = "talune://updater-status";
pub const ATRASO_INICIAL: Duration = Duration::from_secs(30);
pub const INTERVALO_VERIFICACAO: Duration = Duration::from_secs(6 * 60 * 60);
const ARQUIVO_PREFERENCIA: &str = "updater.json";

pub const FASE_OCIOSO: &str = "ocioso";
pub const FASE_VERIFICANDO: &str = "verificando";
pub const FASE_DISPONIVEL: &str = "disponivel";
pub const FASE_BAIXANDO: &str = "baixando";
pub const FASE_PRONTO: &str = "pronto";
pub const FASE_REINICIAR: &str = "reiniciar";
pub const FASE_ERRO: &str = "erro";
pub const FASE_ATUALIZADO: &str = "atualizado";

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UpdaterEstado {
    pub fase: String,
    pub versao: Option<String>,
    pub notas: Option<String>,
    pub progresso: Option<u8>,
    pub erro: Option<String>,
    pub automatico: bool,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UpdaterAutomatico {
    pub automatico: bool,
}

#[derive(Deserialize, Serialize)]
struct PreferenciaUpdater {
    automatico: bool,
}

pub struct Pendente {
    update: Update,
    pacote: Option<Vec<u8>>,
}

pub struct UpdaterCentro {
    estado: Mutex<UpdaterEstado>,
    pendente: Mutex<Option<Pendente>>,
}

impl UpdaterCentro {
    pub fn padrao() -> Self {
        Self {
            estado: Mutex::new(estado_inicial(true)),
            pendente: Mutex::new(None),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MotivoVerificacao {
    ReleaseAusente,
    AlvoAusente,
    Outro,
}

pub fn motivo_do_erro(erro: &ErroAtualizador) -> MotivoVerificacao {
    match erro {
        ErroAtualizador::ReleaseNotFound => MotivoVerificacao::ReleaseAusente,
        ErroAtualizador::TargetNotFound(_) | ErroAtualizador::TargetsNotFound(_) => {
            MotivoVerificacao::AlvoAusente
        }
        _ => MotivoVerificacao::Outro,
    }
}

pub fn silencioso(motivo: &MotivoVerificacao) -> bool {
    matches!(
        motivo,
        MotivoVerificacao::ReleaseAusente | MotivoVerificacao::AlvoAusente
    )
}

pub fn estado_inicial(automatico: bool) -> UpdaterEstado {
    UpdaterEstado {
        fase: String::from(FASE_OCIOSO),
        versao: None,
        notas: None,
        progresso: None,
        erro: None,
        automatico,
    }
}

pub fn progresso_de(baixados: usize, total: Option<u64>) -> Option<u8> {
    let total = total?;
    if total == 0 {
        return None;
    }
    let fracao = (baixados as u128) * 100 / (total as u128);
    Some(fracao.min(100) as u8)
}

pub fn deve_baixar_automatico(automatico: bool, tocando: bool) -> bool {
    automatico && !tocando
}

fn caminho_preferencia(app: &AppHandle) -> Option<std::path::PathBuf> {
    app.path()
        .app_config_dir()
        .map(|pasta| pasta.join(ARQUIVO_PREFERENCIA))
        .ok()
}

pub fn ler_preferencia(app: &AppHandle) -> bool {
    let Some(caminho) = caminho_preferencia(app) else {
        return true;
    };
    let Ok(bytes) = std::fs::read(caminho) else {
        return true;
    };
    serde_json::from_slice::<PreferenciaUpdater>(&bytes)
        .map(|preferencia| preferencia.automatico)
        .unwrap_or(true)
}

fn gravar_preferencia(app: &AppHandle, automatico: bool) {
    let Some(caminho) = caminho_preferencia(app) else {
        return;
    };
    if let Some(pasta) = caminho.parent() {
        let _ = std::fs::create_dir_all(pasta);
    }
    let _ = std::fs::write(
        caminho,
        serde_json::to_vec(&PreferenciaUpdater { automatico }).unwrap_or_default(),
    );
}

pub fn restaurar_preferencia(app: &AppHandle) {
    let automatico = ler_preferencia(app);
    let Some(centro) = app.try_state::<UpdaterCentro>() else {
        return;
    };
    let mut estado = centro
        .estado
        .lock()
        .unwrap_or_else(|erro| erro.into_inner());
    estado.automatico = automatico;
    let copia = estado.clone();
    drop(estado);
    let _ = app.emit(EVENTO, copia);
}

fn publicar(app: &AppHandle, estado: UpdaterEstado) -> UpdaterEstado {
    if let Some(centro) = app.try_state::<UpdaterCentro>() {
        let mut atual = centro
            .estado
            .lock()
            .unwrap_or_else(|erro| erro.into_inner());
        *atual = estado.clone();
    }
    let _ = app.emit(EVENTO, estado.clone());
    estado
}

fn falha(
    app: &AppHandle,
    automatico: bool,
    codigo: &str,
    mensagem: &str,
    retryable: bool,
) -> EngineError {
    publicar(
        app,
        UpdaterEstado {
            fase: String::from(FASE_ERRO),
            versao: None,
            notas: None,
            progresso: None,
            erro: Some(String::from(codigo)),
            automatico,
        },
    );
    EngineError::new(codigo, mensagem, retryable)
}

async fn em_reproducao(app: &AppHandle) -> bool {
    if engine::fake_enabled() {
        return app
            .try_state::<Mutex<FakePlayer>>()
            .and_then(|estado| estado.lock().ok().map(|player| player.em_reproducao()))
            .unwrap_or(false);
    }
    engine::queue_status_of_pipe()
        .await
        .map(|status| status.is_playing)
        .unwrap_or(true)
}

fn tomar_pendente(app: &AppHandle) -> Option<Pendente> {
    app.try_state::<UpdaterCentro>().and_then(|centro| {
        centro
            .pendente
            .lock()
            .ok()
            .and_then(|mut pendente| pendente.take())
    })
}

fn guardar_pendente(app: &AppHandle, pendente: Option<Pendente>) {
    if let Some(centro) = app.try_state::<UpdaterCentro>() {
        if let Ok(mut atual) = centro.pendente.lock() {
            *atual = pendente;
        }
    }
}

fn guardar_pacote(app: &AppHandle, pacote: Option<Vec<u8>>) {
    if let Some(centro) = app.try_state::<UpdaterCentro>() {
        if let Ok(mut pendente) = centro.pendente.lock() {
            if let Some(registro) = pendente.as_mut() {
                registro.pacote = pacote;
            }
        }
    }
}

fn automatico_atual(app: &AppHandle) -> bool {
    app.try_state::<UpdaterCentro>()
        .and_then(|centro| centro.estado.lock().ok().map(|estado| estado.automatico))
        .unwrap_or(true)
}

pub fn estado_atual(app: &AppHandle) -> UpdaterEstado {
    app.try_state::<UpdaterCentro>()
        .and_then(|centro| centro.estado.lock().ok().map(|estado| estado.clone()))
        .unwrap_or_else(|| estado_inicial(true))
}

async fn buscar_remota(app: &AppHandle) -> Result<Option<Update>, ErroAtualizador> {
    if engine::fake_enabled() {
        return Ok(None);
    }
    let atualizador = app.updater().map_err(|_| ErroAtualizador::EmptyEndpoints)?;
    atualizador.check().await
}

fn estado_atualizado(app: &AppHandle, automatico: bool) -> UpdaterEstado {
    guardar_pendente(app, None);
    publicar(
        app,
        UpdaterEstado {
            fase: String::from(FASE_ATUALIZADO),
            versao: None,
            notas: None,
            progresso: None,
            erro: None,
            automatico,
        },
    )
}

pub async fn verificar_agora(app: &AppHandle) -> Result<UpdaterEstado, EngineError> {
    let automatico = automatico_atual(app);
    publicar(
        app,
        UpdaterEstado {
            fase: String::from(FASE_VERIFICANDO),
            versao: None,
            notas: None,
            progresso: None,
            erro: None,
            automatico,
        },
    );
    let remota = match buscar_remota(app).await {
        Ok(remota) => remota,
        Err(erro) if silencioso(&motivo_do_erro(&erro)) => {
            return Ok(estado_atualizado(app, automatico));
        }
        Err(_) => {
            return Err(falha(
                app,
                automatico,
                "update_check_failed",
                "não foi possível verificar a atualização",
                true,
            ));
        }
    };
    let Some(update) = remota else {
        return Ok(estado_atualizado(app, automatico));
    };
    let estado = UpdaterEstado {
        fase: String::from(FASE_DISPONIVEL),
        versao: Some(update.version.clone()),
        notas: update.body.clone(),
        progresso: None,
        erro: None,
        automatico,
    };
    guardar_pendente(
        app,
        Some(Pendente {
            update: update.clone(),
            pacote: None,
        }),
    );
    let estado = publicar(app, estado);
    if deve_baixar_automatico(automatico, em_reproducao(app).await) {
        return baixar_para_instalar(app, update, automatico).await;
    }
    Ok(estado)
}

pub async fn baixar_instalar(app: &AppHandle) -> Result<UpdaterEstado, EngineError> {
    let automatico = automatico_atual(app);
    if let Some(pendente) = tomar_pendente(app) {
        if let Some(pacote) = pendente.pacote {
            return instalar_pacote(app, pendente.update, pacote, automatico).await;
        }
        guardar_pendente(
            app,
            Some(Pendente {
                update: pendente.update,
                pacote: None,
            }),
        );
    }
    publicar(
        app,
        UpdaterEstado {
            fase: String::from(FASE_VERIFICANDO),
            versao: None,
            notas: None,
            progresso: None,
            erro: None,
            automatico,
        },
    );
    let remota = match buscar_remota(app).await {
        Ok(remota) => remota,
        Err(erro) if silencioso(&motivo_do_erro(&erro)) => {
            return Ok(estado_atualizado(app, automatico));
        }
        Err(_) => {
            return Err(falha(
                app,
                automatico,
                "update_check_failed",
                "não foi possível verificar a atualização",
                true,
            ));
        }
    };
    let Some(update) = remota else {
        guardar_pendente(app, None);
        return Err(falha(
            app,
            automatico,
            "update_unavailable",
            "nenhuma atualização disponível",
            true,
        ));
    };
    let pacote = baixar_bytes(app, &update, automatico).await?;
    guardar_pendente(
        app,
        Some(Pendente {
            update: update.clone(),
            pacote: Some(pacote.clone()),
        }),
    );
    instalar_pacote(app, update, pacote, automatico).await
}

pub async fn instalar_agora(app: &AppHandle) -> Result<UpdaterEstado, EngineError> {
    let automatico = automatico_atual(app);
    let Some(pendente) = tomar_pendente(app) else {
        return baixar_instalar(app).await;
    };
    let Some(pacote) = pendente.pacote else {
        guardar_pendente(
            app,
            Some(Pendente {
                update: pendente.update,
                pacote: None,
            }),
        );
        return baixar_instalar(app).await;
    };
    instalar_pacote(app, pendente.update, pacote, automatico).await
}

pub fn reiniciar(app: &AppHandle) {
    engine::shutdown_engine();
    tauri::process::restart(&app.env());
}

async fn baixar_para_instalar(
    app: &AppHandle,
    update: Update,
    automatico: bool,
) -> Result<UpdaterEstado, EngineError> {
    let pacote = baixar_bytes(app, &update, automatico).await?;
    let estado = UpdaterEstado {
        fase: String::from(FASE_PRONTO),
        versao: Some(update.version.clone()),
        notas: update.body.clone(),
        progresso: Some(100),
        erro: None,
        automatico,
    };
    guardar_pacote(app, Some(pacote));
    Ok(publicar(app, estado))
}

async fn baixar_bytes(
    app: &AppHandle,
    update: &Update,
    automatico: bool,
) -> Result<Vec<u8>, EngineError> {
    let versao = update.version.clone();
    let notas = update.body.clone();
    publicar(
        app,
        UpdaterEstado {
            fase: String::from(FASE_BAIXANDO),
            versao: Some(versao.clone()),
            notas: notas.clone(),
            progresso: Some(0),
            erro: None,
            automatico,
        },
    );
    let app_progresso = app.clone();
    let versao_progresso = versao.clone();
    let notas_progresso = notas.clone();
    update
        .download(
            move |baixados, total| {
                publicar(
                    &app_progresso,
                    UpdaterEstado {
                        fase: String::from(FASE_BAIXANDO),
                        versao: Some(versao_progresso.clone()),
                        notas: notas_progresso.clone(),
                        progresso: progresso_de(baixados, total),
                        erro: None,
                        automatico,
                    },
                );
            },
            || {},
        )
        .await
        .map_err(|_| {
            falha(
                app,
                automatico,
                "update_install_failed",
                "não foi possível baixar a atualização",
                true,
            )
        })
}

async fn instalar_pacote(
    app: &AppHandle,
    update: Update,
    pacote: Vec<u8>,
    automatico: bool,
) -> Result<UpdaterEstado, EngineError> {
    let versao = update.version.clone();
    let notas = update.body.clone();
    engine::shutdown_engine();
    update.install(&pacote).map_err(|_| {
        falha(
            app,
            automatico,
            "update_install_failed",
            "não foi possível instalar a atualização",
            true,
        )
    })?;
    guardar_pendente(app, None);
    Ok(publicar(
        app,
        UpdaterEstado {
            fase: String::from(FASE_REINICIAR),
            versao: Some(versao),
            notas,
            progresso: Some(100),
            erro: None,
            automatico,
        },
    ))
}

pub fn adiar(app: &AppHandle) -> UpdaterEstado {
    guardar_pendente(app, None);
    publicar(app, estado_inicial(automatico_atual(app)))
}

pub fn definir_automatico(app: &AppHandle, automatico: bool) -> UpdaterEstado {
    gravar_preferencia(app, automatico);
    publicar(app, estado_inicial(automatico))
}

pub async fn ciclo_periodico(app: AppHandle) {
    tokio::time::sleep(ATRASO_INICIAL).await;
    loop {
        let _ = verificar_agora(&app).await;
        tokio::time::sleep(INTERVALO_VERIFICACAO).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inicial_e_ocioso_com_a_preferencia() {
        let estado = estado_inicial(true);

        assert_eq!(estado.fase, FASE_OCIOSO);
        assert!(estado.automatico);
        assert_eq!(estado.versao, None);

        let desligado = estado_inicial(false);

        assert!(!desligado.automatico);
    }

    #[test]
    fn progresso_converte_baixados_em_percentual() {
        assert_eq!(progresso_de(0, Some(100)), Some(0));
        assert_eq!(progresso_de(50, Some(100)), Some(50));
        assert_eq!(progresso_de(100, Some(100)), Some(100));
        assert_eq!(progresso_de(150, Some(100)), Some(100));
        assert_eq!(progresso_de(10, Some(0)), None);
        assert_eq!(progresso_de(10, None), None);
    }

    #[test]
    fn automatico_so_baixa_sem_reproducao() {
        assert!(deve_baixar_automatico(true, false));
        assert!(!deve_baixar_automatico(true, true));
        assert!(!deve_baixar_automatico(false, false));
        assert!(!deve_baixar_automatico(false, true));
    }

    #[test]
    fn ausencia_de_release_ou_plataforma_e_silenciosa() {
        assert!(silencioso(&MotivoVerificacao::ReleaseAusente));
        assert!(silencioso(&MotivoVerificacao::AlvoAusente));
        assert!(!silencioso(&MotivoVerificacao::Outro));
    }

    #[test]
    fn fase_reiniciar_existe_para_instalacao_manual() {
        assert_eq!(FASE_REINICIAR, "reiniciar");
        assert_ne!(FASE_REINICIAR, FASE_PRONTO);
    }
}
