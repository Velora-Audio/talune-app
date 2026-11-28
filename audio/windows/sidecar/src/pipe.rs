use anyhow::{Context, Result};
use std::ffi::c_void;
use std::mem::size_of;
use tokio::net::windows::named_pipe::NamedPipeServer;
use windows::core::{HSTRING, PWSTR};
use windows::Win32::Foundation::{CloseHandle, LocalFree, HANDLE, HLOCAL};
use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows::Win32::Security::{
    AddAccessAllowedAce, GetTokenInformation, InitializeAcl, InitializeSecurityDescriptor,
    SetSecurityDescriptorDacl, TokenUser, ACL, ACL_REVISION, PSECURITY_DESCRIPTOR, PSID,
    TOKEN_QUERY, TOKEN_USER,
};
use windows::Win32::Storage::FileSystem::{
    FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, FILE_GENERIC_READ, FILE_GENERIC_WRITE,
    PIPE_ACCESS_DUPLEX,
};
use windows::Win32::System::Pipes::{
    CreateNamedPipeW, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE,
    PIPE_UNLIMITED_INSTANCES, PIPE_WAIT,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

const PIPE_PREFIX: &str = r"\\.\pipe\talune";
const PIPE_BUFFER_BYTES: u32 = 64 * 1024;
const ACL_STORAGE_WORDS: usize = 64;

struct PipeSecurity {
    descriptor: windows::Win32::Security::SECURITY_DESCRIPTOR,
    _acl: Box<[u32; ACL_STORAGE_WORDS]>,
    sid: PSID,
}

impl PipeSecurity {
    fn new(sid_text: &str) -> Result<Self> {
        let sid = sid_from_string(sid_text)?;
        let mut acl = Box::new([0u32; ACL_STORAGE_WORDS]);
        let mut descriptor = windows::Win32::Security::SECURITY_DESCRIPTOR::default();
        let acl_ptr = acl.as_mut_ptr() as *mut ACL;
        let access = (FILE_GENERIC_READ | FILE_GENERIC_WRITE).0;
        unsafe {
            InitializeSecurityDescriptor(
                PSECURITY_DESCRIPTOR(&mut descriptor as *mut _ as *mut c_void),
                1,
            )
            .context("iniciar descritor de segurança")?;
            InitializeAcl(
                acl_ptr,
                size_of::<[u32; ACL_STORAGE_WORDS]>() as u32,
                ACL_REVISION,
            )
            .context("iniciar ACL")?;
            AddAccessAllowedAce(acl_ptr, ACL_REVISION, access, sid)
                .context("adicionar ACE do usuário")?;
            SetSecurityDescriptorDacl(
                PSECURITY_DESCRIPTOR(&mut descriptor as *mut _ as *mut c_void),
                true,
                Some(acl_ptr as *const ACL),
                false,
            )
            .context("definir DACL")?;
        }
        Ok(Self {
            descriptor,
            _acl: acl,
            sid,
        })
    }
}

impl Drop for PipeSecurity {
    fn drop(&mut self) {
        unsafe {
            let _ = LocalFree(Some(HLOCAL(self.sid.0)));
        }
    }
}

fn sid_from_string(sid_text: &str) -> Result<PSID> {
    let name = HSTRING::from(sid_text);
    let mut sid = PSID::default();
    unsafe { windows::Win32::Security::Authorization::ConvertStringSidToSidW(&name, &mut sid) }
        .context("converter SID em descritor")?;
    Ok(sid)
}

pub fn current_user_sid() -> Result<String> {
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)
            .context("abrir token do processo")?;
        let mut buffer = [0u64; 64];
        let mut needed = 0u32;
        let queried = GetTokenInformation(
            token,
            TokenUser,
            Some(buffer.as_mut_ptr() as *mut c_void),
            size_of::<[u64; 64]>() as u32,
            &mut needed,
        );
        let _ = CloseHandle(token);
        queried.context("ler usuário do token")?;
        let user = &*(buffer.as_ptr() as *const TOKEN_USER);
        let mut raw = PWSTR::null();
        ConvertSidToStringSidW(user.User.Sid, &mut raw).context("converter SID em texto")?;
        let text = raw.to_string().context("SID inválido")?;
        let _ = LocalFree(Some(HLOCAL(raw.0 as _)));
        Ok(text)
    }
}

pub fn pipe_name_for_sid(sid: &str) -> String {
    let safe: String = sid
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '-' {
                character
            } else {
                '_'
            }
        })
        .collect();
    format!("{PIPE_PREFIX}-{safe}")
}

pub fn create_pipe(name: &str, sid_text: &str, first: bool) -> Result<NamedPipeServer> {
    let security = PipeSecurity::new(sid_text)?;
    let attributes = windows::Win32::Security::SECURITY_ATTRIBUTES {
        nLength: size_of::<windows::Win32::Security::SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: &security.descriptor as *const _ as *mut c_void,
        bInheritHandle: windows::core::BOOL(0),
    };
    let mode = if first {
        PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED | FILE_FLAG_FIRST_PIPE_INSTANCE
    } else {
        PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED
    };
    let wide = HSTRING::from(name);
    let handle = unsafe {
        CreateNamedPipeW(
            &wide,
            mode,
            PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
            PIPE_UNLIMITED_INSTANCES,
            PIPE_BUFFER_BYTES,
            PIPE_BUFFER_BYTES,
            0,
            Some(&attributes),
        )
    };
    if handle.is_invalid() {
        return Err(windows::core::Error::from_thread())
            .with_context(|| format!("criar named pipe {name}"));
    }
    let server = unsafe { NamedPipeServer::from_raw_handle(handle.0) };
    if server.is_err() {
        unsafe {
            let _ = CloseHandle(handle);
        }
    }
    server.context("registrar named pipe no runtime")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pipe_name_is_per_user_and_sanitized() {
        let name = pipe_name_for_sid("S-1-5-21-1-2-3-1001");
        assert_eq!(name, r"\\.\pipe\talune-S-1-5-21-1-2-3-1001");
        let sanitized = pipe_name_for_sid(r"S-1-5-21\..\evil");
        let suffix = sanitized.trim_start_matches(PIPE_PREFIX);
        assert!(!suffix.contains('\\'));
        assert!(sanitized.starts_with(r"\\.\pipe\talune-S-1-5-21"));
    }

    #[test]
    fn current_user_has_a_sid() {
        let sid = current_user_sid().expect("SID do usuário");
        assert!(sid.starts_with("S-1-"));
    }

    #[tokio::test]
    async fn pipe_creation_restricts_the_first_instance_to_the_user() {
        let sid = current_user_sid().expect("SID do usuário");
        let name = pipe_name_for_sid(&format!(
            "{}-{}-{}",
            sid,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|elapsed| elapsed.as_nanos())
                .unwrap_or_default()
        ));
        let first = create_pipe(&name, &sid, true).expect("primeira instância");
        assert!(create_pipe(&name, &sid, true).is_err());
        drop(first);
    }
}
