use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientInfo {
    pub version: &'static str,
}

#[tauri::command]
pub fn client_info() -> ClientInfo {
    ClientInfo {
        version: env!("CARGO_PKG_VERSION"),
    }
}
