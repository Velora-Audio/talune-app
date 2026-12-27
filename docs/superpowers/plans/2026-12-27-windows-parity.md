# Plano — paridade Windows do Talune GPUI

Fonte: recon `.superpowers/sdd/2026-12-27-playerbar-blur/recon/windows.md` (app antigo `talune-windows` = WinUI/reactor; Tauri em `legacy/client`). Base: branch `work/w1` (Windows já compila: 05ac9f3..84bfc24).

## Global Constraints
- Rust 1.98.0 estável. NUNCA `#[cfg(...)]` sobre expressão solta (E0658): use bloco `#[cfg(...)] { ...; }` ou item.
- Código Windows sempre atrás de `#[cfg(target_os = "windows")]`; Linux e macOS sem mudança de comportamento.
- Win32: use o crate `windows-sys = "0.61"` (já está no Cargo.lock), declarado SÓ em `[target.'cfg(target_os = "windows")'.dependencies]` do crate que usa, com as features mínimas. Nada de crate novo além dele e de `winresource` (Task 5).
- Comentários e mensagens em português, como o código existente. Sem segredos em log.
- Gate obrigatório antes de cada commit (o orquestrador roda o mesmo):
  1. `cargo test --workspace --no-fail-fast` verde;
  2. check cruzado Windows sem `error`:
     `nix-shell /home/gusmunix/Developer/Talune-GPUI/.superpowers/sdd/2026-12-27-windows-parity/wincheck.nix --run 'cargo check -p talune-app --target x86_64-pc-windows-gnu --target-dir target/wincheck'`
- Lógica Windows que der para isolar em função pura (montar string de comando, nome de pipe, parse) ganha teste unitário que roda no Linux.
- Faça só a sua task. Commits `fix(windows): ...` ou `feat(windows): ...`. Sem `git stash`.

### Task 1: sem janela de console no Windows
Files: crates/app/src/main.rs
- Primeira linha do arquivo: `#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]` (em debug o console fica, para logs).
- Teste: nenhum novo; gate verde.

### Task 2: iniciar com o sistema no Windows (HKCU Run)
Files: crates/platform/src/autostart.rs, crates/platform/src/lib.rs, crates/platform/Cargo.toml, crates/app/src/main.rs
- `lib.rs`: `autostart` existe em `any(target_os = "linux", target_os = "windows")`.
- Em autostart.rs, as funções públicas (`supported`, `sync`, `enable`, `disable`, `is_enabled`) mantêm assinatura; no Windows gravam/apagam/leem o valor `Talune` em `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` com `RegSetValueExW`/`RegDeleteKeyValueW`/`RegGetValueW` (windows-sys features `Win32_Foundation`, `Win32_System_Registry`). O valor é `"<caminho do exe>"` + ` --minimized` quando `minimized`. `profile` vazio = perfil padrão (igual ao Linux; outros perfis: no-op Ok).
- Função pura `fn run_command(program: &Path, minimized: bool) -> String` (aspas no caminho), testada no Linux (fora do cfg windows ou com `#[cfg(any(test, windows))]`).
- `desktop_entry` e o código XDG continuam Linux-only.
- main.rs: o bloco do autostart (hoje `#[cfg(target_os = "linux")]`) passa a `#[cfg(any(target_os = "linux", target_os = "windows"))]`. Conferir se a tela de Ajustes que liga/desliga o autostart (procure `autostart::` em crates/app/src) também fica disponível no Windows; ajuste os cfg dela do mesmo jeito.

### Task 3: instância única no Windows
Files: crates/platform/src/instance.rs, crates/platform/Cargo.toml, crates/app/src/main.rs
- Hoje fora do Unix `claim_in` devolve guarda sem lock e `exchange` falha: no Windows abre N cópias e a 2ª não foca a 1ª.
- Implementar no Windows, reaproveitando o MESMO protocolo de texto já usado no Unix (parse de comandos, `Reply`, `ControlCommand`, fila `commands` da `Guard`):
  - lock: mutex nomeado `Local\talune-<app>-<hash do dir>` via `CreateMutexW`; `GetLastError()==ERROR_ALREADY_EXISTS` → `None`.
  - canal: named pipe `\\.\pipe\talune-<app>-<hash do dir>` (`CreateNamedPipeW` com `PIPE_REJECT_REMOTE_CLIENTS`, uma thread aceitando conexões em loop, uma requisição por conexão, mesma semântica do socket Unix); `exchange` abre o pipe como arquivo (`std::fs::OpenOptions` em `\\.\pipe\...` funciona) e troca uma linha.
  - Nome derivado de forma determinística do `dir`; função pura `fn pipe_name(dir: &Path, app: &str) -> String` testada no Linux.
- main.rs: o ramo `else` do claim chama `send(..., "show")` em todas as plataformas (remover o `#[cfg(not(unix))]` que só imprime).
- Unix: zero mudança de comportamento; os testes Unix existentes continuam verdes.
- windows-sys features: `Win32_Foundation`, `Win32_System_Threading`, `Win32_System_Pipes`, `Win32_Storage_FileSystem`, `Win32_Security` (somente as necessárias).

### Task 4: listar e escolher o dispositivo de áudio no Windows (WASAPI)
Files: crates/audio-out/src/wasapi.rs, crates/audio-out/src/lib.rs, crates/app/src/play.rs, crates/app/src/shell/mod.rs
- Referência: `/home/gusmunix/Developer/Velora Audio/source/talune-windows/engine/src/win.rs` — `list_devices` (l.432-461, `DeviceEnumerator`, default primeiro, depois por nome) e `resolve_device` (l.404, por id; não achou → fallback para o default com log).
- audio-out (Windows): `pub fn devices() -> Vec<AudioDevice>` com a MESMA struct `AudioDevice { id, name, .. }` usada no Linux — mova `AudioDevice` para um módulo comum (ex.: `output.rs`) e reexporte em todas as plataformas, sem mudar os campos que o Linux usa. `WasapiFactory` passa a ter `pub device_id: Option<String>`; `open_stream` usa o dispositivo pelo id quando houver, senão o default.
- O id persistido do Linux é `"default"` ou `hw:...`; no Windows `"default"` = padrão do sistema, qualquer outro = id WASAPI.
- app: `output_factory(device_id)` no Windows passa `device_id` (sem o `let _ = device_id`); `dispositivos_audio()` no Windows chama `audio_out::devices()`. macOS fica como está (vazio / CoreAudioFactory).
- Modo exclusivo / bit-perfect: FORA desta task.
- Teste: função pura de ordenação/seleção (`fn ordenar(devs)`/`fn escolher(id, devs)`) testável no Linux.

### Task 5: ícone do executável no Windows
Files: crates/app/build.rs (novo), crates/app/Cargo.toml, packaging/windows/talune.ico (novo)
- Copie `legacy/client/src-tauri/icons/icon.ico` para `packaging/windows/talune.ico`.
- build.rs: só quando `CARGO_CFG_TARGET_OS == "windows"` (checar a env var em runtime do build script, não `cfg!`), usar `winresource::WindowsResource::new().set_icon("../../packaging/windows/talune.ico")` + `set("ProductName","Talune")` + `compile()`; erro no compile → `println!("cargo:warning=...")` sem falhar o build. Em Linux/macOS o build.rs não faz nada.
- Cargo.toml: `[build-dependencies] winresource = "0.1"` (licença MIT; registre em THIRD-PARTY.md se o arquivo existir na raiz).
- Gate: o check cruzado Windows roda o build.rs (precisa do `x86_64-w64-mingw32-windres` do shell nix: se o nome do windres não for achado automaticamente, configure via `set_windres_path` só quando a env `WINDRES` existir).
