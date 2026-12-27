//! "Iniciar com o sistema" (autostart) e a flag `--minimized`.
//!
//! O Linux lê `~/.config/autostart/*.desktop` no início da sessão: escrever
//! lá um `.desktop` que aponta para o executável atual faz o app abrir no
//! login. O Windows lê o valor `Talune` em
//! `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`: gravar nele
//! `"<exe>" --minimized` faz o mesmo. Nos dois casos a entrada é refeita a
//! cada início com a preferência ligada — se o executável mudou de lugar
//! (AppImage novo, `cargo install` em outro prefixo), a entrada segue o
//! novo lugar; com a preferência desligada, uma entrada órfã é removida.
//! A entrada carrega [`MINIMIZED_FLAG`]: um início por login abre
//! minimizado, nunca um início que a pessoa fez.
//!
//! macOS não tem item de login aqui e o Flatpak não escreve fora do sandbox,
//! então o módulo só existe no Linux e no Windows. Um perfil alternativo
//! também nunca registra nada: é cópia de teste, e uma entrada para ele
//! iniciaria em todo login. Os testes do Linux apontam o registro para
//! outro lugar com [`OVERRIDE_ENV`].

use std::path::{Path, PathBuf};

/// A flag que um início por login carrega.
pub const MINIMIZED_FLAG: &str = "--minimized";

/// Onde os testes registram em vez do lugar real: uma pasta qualquer.
pub const OVERRIDE_ENV: &str = "TIDALGPUI_AUTOSTART_TEST";

/// O nome do arquivo `.desktop` (o mesmo da instância única).
#[cfg(target_os = "linux")]
const FILE_NAME: &str = "talune.desktop";

/// Se esta plataforma pode iniciar o app no login: fora do Flatpak (que não
/// escreve fora do sandbox) e sem a sobreposição de teste.
#[cfg(target_os = "linux")]
pub fn supported() -> bool {
    if std::env::var_os(OVERRIDE_ENV).is_some() {
        return true;
    }
    std::env::var_os("FLATPAK_ID").is_none()
}

/// No Windows o valor `Run` do HKCU do próprio usuário é sempre gravável.
#[cfg(target_os = "windows")]
pub fn supported() -> bool {
    true
}

/// Uma entrada XDG autostart que roda `program`.
///
/// O caminho vai entre aspas, com `"`, `` ` ``, `$` e `\` escapados e `%`
/// dobrado (regra de `Exec`; um `%u` no caminho viraria a URL), e a flag
/// [`MINIMIZED_FLAG`] entra quando `minimized`.
#[cfg(target_os = "linux")]
pub fn desktop_entry(program: &Path, minimized: bool) -> String {
    let mut exec = crate::scheme::exec_quote(program);
    if minimized {
        exec.push(' ');
        exec.push_str(MINIMIZED_FLAG);
    }
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=TidalGPUI\n\
         GenericName=Music Player\n\
         Comment=A native TIDAL client\n\
         Exec={exec}\n\
         Terminal=false\n\
         X-GNOME-Autostart-enabled=true\n"
    )
}

/// O comando que o valor `Run` do registro roda no Windows: o caminho do
/// programa entre aspas (um caminho com espaços continua um argumento só)
/// e a flag [`MINIMIZED_FLAG`] quando `minimized`. Pura, para o teste rodar
/// em qualquer plataforma.
#[cfg(any(target_os = "windows", test))]
fn run_command(program: &Path, minimized: bool) -> String {
    let mut command = format!("\"{}\"", program.display());
    if minimized {
        command.push(' ');
        command.push_str(MINIMIZED_FLAG);
    }
    command
}

/// A pasta da entrada: `$XDG_CONFIG_HOME/autostart` (ou
/// `$HOME/.config/autostart`) — o lugar que a especificação XDG autostart
/// manda, não o diretório do app —, ou a pasta do [`OVERRIDE_ENV`].
#[cfg(target_os = "linux")]
fn folder() -> Result<PathBuf, String> {
    if let Some(folder) = std::env::var_os(OVERRIDE_ENV) {
        return Ok(PathBuf::from(folder));
    }
    let base = directories::BaseDirs::new().ok_or("sem diretório de configuração do usuário")?;
    Ok(base.config_dir().join("autostart"))
}
/// O programa que o login deve rodar: o AppImage (`$APPIMAGE` sobrevive ao
/// fim do processo) ou o executável atual — trocando o binário embrulhado
/// do Nix pelo wrapper, como o `.desktop` do esquema faz.
#[cfg(target_os = "linux")]
fn program() -> Option<PathBuf> {
    if let Some(appimage) = std::env::var_os("APPIMAGE").filter(|value| !value.is_empty()) {
        return Some(PathBuf::from(appimage));
    }
    std::env::current_exe()
        .ok()
        .map(|exe| crate::scheme::unwrap_nix_wrapper(&exe))
}

/// No Windows o programa do login é o executável atual, sem embrulhos.
#[cfg(target_os = "windows")]
fn program() -> Option<PathBuf> {
    std::env::current_exe().ok()
}

/// Aplica a preferência no início do app: liga (e atualiza) a entrada quando
/// `enabled`, remove quando não. Um perfil alternativo (`profile` não vazio)
/// nunca registra nada.
pub fn sync(enabled: bool, minimized: bool, profile: &str) -> Result<(), String> {
    if !profile.trim().is_empty() {
        return Ok(());
    }
    apply(enabled, minimized)
}

/// Liga o autostart (reescreve a entrada, seguindo o executável atual).
pub fn enable(minimized: bool) -> Result<(), String> {
    apply(true, minimized)
}

/// Desliga o autostart (remove a entrada; ausente já está feito).
pub fn disable() -> Result<(), String> {
    apply(false, false)
}

/// A entrada está no lugar, apontando para este programa (com ou sem a
/// flag [`MINIMIZED_FLAG`])?
#[cfg(target_os = "linux")]
pub fn is_enabled() -> bool {
    let Ok(file) = file() else {
        return false;
    };
    let Some(program) = program() else {
        return false;
    };
    std::fs::read_to_string(&file)
        .is_ok_and(|text| text.contains(&format!("Exec={}", crate::scheme::exec_quote(&program))))
}

/// No Windows: o valor `Run` está gravado, apontando para este programa
/// (com ou sem a flag [`MINIMIZED_FLAG`]).
#[cfg(target_os = "windows")]
pub fn is_enabled() -> bool {
    let Some(program) = program() else {
        return false;
    };
    read_run_value().is_some_and(|value| value.starts_with(&run_command(&program, false)))
}

#[cfg(target_os = "linux")]
fn file() -> Result<PathBuf, String> {
    Ok(folder()?.join(FILE_NAME))
}

#[cfg(target_os = "linux")]
fn apply(enabled: bool, minimized: bool) -> Result<(), String> {
    let file = file()?;
    if !enabled {
        return match std::fs::remove_file(&file) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.to_string()),
            _ => Ok(()),
        };
    }
    let program = program().ok_or("não achei o programa para o login iniciar")?;
    let entry = desktop_entry(&program, minimized);
    // Igual ao que já está lá: nada a fazer — o arquivo não é reescrito a
    // cada início (o mtime fica, e um diretório só de leitura não vira erro).
    if std::fs::read_to_string(&file).is_ok_and(|current| current == entry) {
        return Ok(());
    }
    crate::fs::write_atomic(&file, entry.as_bytes()).map_err(|error| error.to_string())
}

/// A chave `Run` do HKCU: o login do Windows roda tudo que está gravado aqui.
#[cfg(target_os = "windows")]
const RUN_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

/// O nome do valor dentro da chave [`RUN_SUBKEY`].
#[cfg(target_os = "windows")]
const VALUE_NAME: &str = "Talune";

/// Texto em UTF-16 terminado em nulo, como a API do registro espera.
#[cfg(target_os = "windows")]
fn wide(text: &str) -> Vec<u16> {
    let mut units: Vec<u16> = text.encode_utf16().collect();
    units.push(0);
    units
}

/// O valor atual de `Talune` no `Run`, se gravado. Ausente ou ilegível é
/// `None`: quem chama trata os dois como "nada gravado" (regra da
/// comparação antes de escrever, igual ao arquivo do Linux).
#[cfg(target_os = "windows")]
fn read_run_value() -> Option<String> {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_SZ, RegGetValueW};

    let subkey = wide(RUN_SUBKEY);
    let value_name = wide(VALUE_NAME);
    // Primeira leitura só com o tamanho: `pvdata` nulo devolve em bytes o
    // que uma leitura de verdade precisa.
    let mut needed: u32 = 0;
    let code = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            value_name.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut needed,
        )
    };
    if code != ERROR_SUCCESS || needed == 0 {
        return None;
    }
    let mut buffer = vec![0u8; needed as usize];
    let mut size = needed;
    let code = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            value_name.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buffer.as_mut_ptr().cast::<std::ffi::c_void>(),
            &mut size,
        )
    };
    if code != ERROR_SUCCESS {
        return None;
    }
    let units: Vec<u16> = buffer
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .collect();
    let end = units
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(units.len());
    Some(String::from_utf16_lossy(&units[..end]))
}

#[cfg(target_os = "windows")]
fn apply(enabled: bool, minimized: bool) -> Result<(), String> {
    use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, REG_SZ, RegCloseKey, RegCreateKeyW, RegDeleteKeyValueW,
        RegSetValueExW,
    };

    let subkey = wide(RUN_SUBKEY);
    let value_name = wide(VALUE_NAME);
    if !enabled {
        // Apagar valor ausente já está feito (o `NotFound` do Linux).
        let code =
            unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, subkey.as_ptr(), value_name.as_ptr()) };
        return if code == ERROR_SUCCESS || code == ERROR_FILE_NOT_FOUND {
            Ok(())
        } else {
            Err(format!(
                "falha ao apagar {VALUE_NAME} do registro (código {code})"
            ))
        };
    }
    let program = program().ok_or("não achei o programa para o login iniciar")?;
    let command = run_command(&program, minimized);
    // Igual ao que já está lá: nada a fazer (como no arquivo do Linux).
    if read_run_value().as_deref() == Some(command.as_str()) {
        return Ok(());
    }
    // `RegSetValueExW` grava numa chave já aberta: abre o `Run` (criando-o
    // se faltar). O `RegCreateKeyW` dispensa a feature `Win32_Security` que
    // o `RegCreateKeyExW` arrasta só pelo descritor de segurança nulo.
    let mut key: HKEY = std::ptr::null_mut();
    let code = unsafe { RegCreateKeyW(HKEY_CURRENT_USER, subkey.as_ptr(), &mut key) };
    if code != ERROR_SUCCESS {
        return Err(format!(
            "falha ao abrir a chave Run do registro (código {code})"
        ));
    }
    let data = wide(&command);
    let code = unsafe {
        RegSetValueExW(
            key,
            value_name.as_ptr(),
            0,
            REG_SZ,
            data.as_ptr().cast::<u8>(),
            (data.len() * std::mem::size_of::<u16>()) as u32,
        )
    };
    unsafe { RegCloseKey(key) };
    if code != ERROR_SUCCESS {
        return Err(format!(
            "falha ao gravar {VALUE_NAME} no registro (código {code})"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(target_os = "linux")]
    use std::os::unix::fs::PermissionsExt;
    #[cfg(target_os = "linux")]
    use std::sync::{Mutex, MutexGuard, PoisonError};

    /// Os testes deste módulo mexem em variáveis de ambiente (globais ao
    /// processo, que o cargo roda em paralelo): o mutex serializa os que
    /// mexem, e cada um limpa ao sair.
    #[cfg(target_os = "linux")]
    fn env_lock() -> MutexGuard<'static, ()> {
        static LOCK: Mutex<()> = Mutex::new(());
        LOCK.lock().unwrap_or_else(PoisonError::into_inner)
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn autostart_entry_written_atomically_and_idempotent() {
        let _guard = env_lock();
        let folder = tempfile::tempdir().expect("diretório temporário");
        // SAFETY: os testes deste módulo (serializados pelo mutex) são os
        // únicos a ler a variável nesta prova.
        unsafe { std::env::set_var(OVERRIDE_ENV, folder.path()) };

        // A primeira escrita: a entrada no lugar, com a flag do login.
        sync(true, true, "").expect("escreve a entrada");
        let file = folder.path().join(FILE_NAME);
        let text = std::fs::read_to_string(&file).expect("arquivo gravado");
        assert!(text.starts_with("[Desktop Entry]\n"), "{text}");
        assert!(
            text.contains(&format!("Exec=\"{}\" --minimized\n", exe_for_test())),
            "{text}"
        );
        assert!(text.contains("X-GNOME-Autostart-enabled=true\n"), "{text}");
        // Atômica: gravação tmp+rename não deixa temporário para trás.
        let names: Vec<_> = std::fs::read_dir(folder.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(names, [file.file_name().unwrap()], "sem temporários");

        // Idempotente: com o diretório só para leitura, o segundo sync com
        // o mesmo conteúdo NÃO tenta escrever (compare-before-write) — se
        // tentasse, o temporário falharia por falta de permissão.
        std::fs::set_permissions(folder.path(), std::fs::Permissions::from_mode(0o500))
            .expect("diretório só de leitura");
        sync(true, true, "").expect("conteúdo igual não reescreve");

        // De volta à escrita: tirar a flag refaz o arquivo.
        std::fs::set_permissions(folder.path(), std::fs::Permissions::from_mode(0o700))
            .expect("diretório gravável");
        sync(true, false, "").expect("refaz sem a flag");
        let text = std::fs::read_to_string(&file).expect("arquivo");
        assert!(!text.contains(MINIMIZED_FLAG), "{text}");
        assert!(is_enabled(), "a entrada aponta para este programa");

        // Desligar remove; remover de novo já está feito; perfil nunca registra.
        disable().expect("remove");
        assert!(!file.exists(), "desligar remove a entrada");
        assert!(!is_enabled());
        disable().expect("ausente já está feito");
        sync(true, true, "dev").expect("perfil não registra");
        assert!(!file.exists(), "perfil alternativo não escreve");

        // SAFETY: fim da prova; ninguém mais lê a variável.
        unsafe { std::env::remove_var(OVERRIDE_ENV) };
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn autostart_unsupported_on_flatpak() {
        let _guard = env_lock();
        // SAFETY: os testes deste módulo (serializados pelo mutex) são os
        // únicos a ler as variáveis nesta prova.
        unsafe { std::env::remove_var(OVERRIDE_ENV) };
        unsafe { std::env::set_var("FLATPAK_ID", "com.talune.TidalGPUI") };
        assert!(!supported(), "Flatpak não escreve fora do sandbox");
        unsafe { std::env::remove_var("FLATPAK_ID") };
        assert!(supported(), "Linux sem Flatpak: suportado");
    }

    #[test]
    fn run_command_quotes_program_and_appends_minimized_flag() {
        let program = Path::new(r"C:\Users\eu\Talune\talune.exe");
        assert_eq!(
            run_command(program, false),
            r#""C:\Users\eu\Talune\talune.exe""#
        );
        assert_eq!(
            run_command(program, true),
            r#""C:\Users\eu\Talune\talune.exe" --minimized"#
        );
        // Espaços no caminho ficam dentro das aspas.
        let com_espaco = Path::new(r"C:\Arquivos de Programas\Talune.exe");
        assert_eq!(
            run_command(com_espaco, true),
            r#""C:\Arquivos de Programas\Talune.exe" --minimized"#
        );
    }

    /// O caminho do executável que o teste espera no `Exec`: o `current_exe`
    /// real (o teste roda no binário de teste, com caminho que pode conter
    /// espaços — as aspas/escapes servem para isso).
    #[cfg(target_os = "linux")]
    fn exe_for_test() -> String {
        std::env::current_exe()
            .map(|exe| exe.to_string_lossy().into_owned())
            .expect("executável do teste")
    }
}
