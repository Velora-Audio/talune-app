# Spec: cofre macOS (keychain-cli para SecretVault)

## Capability Map aprovada

| module id | Responsabilidade | Depende de |
|---|---|---|
| cofre-macos | trocar Keychain via CLI `security` por SecretVault via security-framework no Mac, sem perder sessão | talune-audio/apple/secret, talune-core talune-api secret/store, engine mac |

Build order: cofre-macos sozinho. Fora do escopo: Windows DPAPI, FileStore fora do macOS, tela de login, Last.fm scrobble.

## Objective

Decidir onde mora o segredo no macOS e eliminar o segredo em argv. Hoje `MacEngine::start` usa `default_store()` e grava tokens que mantêm o app logado e tocando. Sucesso: mesma sessão sobrevive à troca, nenhum segredo aparece em `ps`, falha de acesso não vira deslogado silencioso.

## Contexto verificado no código

- `talune-core/crates/talune-api/src/secret.rs:13-19`: `default_store()` devolve `KeychainStore` no macOS e `FileStore` fora dele.
- `talune-core/crates/talune-api/src/secret.rs:26-43`: `KeychainStore::load` chama `security find-generic-password -s Talune -a <conta> -w`; qualquer erro de spawn (`:30-33`) ou status não-zero (`:34-36`) devolve `Ok(None)`.
- `talune-core/crates/talune-api/src/secret.rs:45-63`: `save` chama `security add-generic-password -U -s Talune -a <conta> -w <valor>` com o segredo em argv; `clear` (`:65-70`) ignora erro.
- `talune-core/crates/talune-api/src/secret.rs:23`: service `Talune`.
- `talune-core/crates/talune-api/src/store.rs:44`: conta `tokens` (`pub(crate) const ACCOUNT`).
- `talune-core/crates/talune-api/src/lastfm.rs:17`: conta `lastfm.session` (`pub const SESSION_ACCOUNT`); `lastfm.rs:172-187`: `LastFmSession::load`/`save`/`clear` usam o mesmo trait `SecretStore`, então a mesma bridge cobre as duas contas.
- `talune-audio/apple/secret/src/store.rs:1-9`: alternativa pronta com `security-framework`, service `Talune/secrets`, `ITEM_NOT_FOUND -25300`.
- `talune-audio/apple/secret/src/store.rs:13-31`: `Secret` sem `Debug`, com `Drop` zerando bytes; só `SecretError` tem `Debug` (`:33`).
- `talune-audio/apple/secret/src/store.rs:55-78`: `SecretVault` com worker em thread dedicada (`talune-secret`).
- `talune-audio/apple/secret/src/store.rs:163-193`: `load` distingue não-encontrado (`Ok(None)`) de erro (`Err`); `save`/`clear` com `safe_account` (`:195-211`, `clear` idempotente).
- `talune-client/engine/src/root.rs:81-105`: Windows já resolve o mesmo problema com `VaultBridge`, adaptando o cofre nativo ao trait `SecretStore` do core.
- `talune-client/engine/src/mac.rs:41-58`: `MacEngine::start` monta `default_store()` e trata qualquer falha de `valid_tokens` como sessão vazia com `eprintln`, seguindo deslogado.

## Regra de corte

Pelo teste de decisão do ADR 0005 da raiz (chama API de SO, então é `talune-audio`), o `secret.rs` do core viola a regra: ele chama Keychain via subprocesso `security` (spawn de processo + API de SO) dentro de `talune-core`, que pela tabela do ADR só faz fila, auth, persistência e normalização, nunca API de SO. O core deveria expor só o trait `SecretStore`; o acesso ao Keychain deveria morar em `talune-audio/apple/secret`, com o composition root do cliente injetando a bridge. A exceção histórica se explica: `default_store()` mantém o core usável fora do app, mas no Mac ela vaza plataforma para dentro do núcleo.

## Opções

### A. Manter CLI `security`

Nada muda. Custo zero, sessão atual preservada. Mantém segredo em argv visível em `ps`, `load` opaco que confunde acesso negado com item ausente, e a violação da regra de corte. Rejeitar, salvo ordem explícita do dono para não mexer em cofre funcionando.

### B. Migrar para `talune-audio/apple/secret` via bridge no engine mac (recomendada)

Espelhar `VaultBridge` de `engine/src/root.rs:81-105` no `engine/src/mac.rs`: abrir `SecretVault`, adaptar para o trait `talune_api::secret::SecretStore` e injetar no `Auth`, sem passar por `default_store()`. Herda `Secret` zeroizado, worker dedicado, sanitização de conta e distinção não-encontrado contra erro. Exige migração de service (`Talune` para `Talune/secrets`) e erro não-opaco na bridge. Alinha Windows e Mac no mesmo desenho e tira SO do core no caminho do app.

### C. security-framework direto no core

Trocar o subprocesso por chamadas `security-framework` dentro de `talune-api`. Elimina argv mas mantém SO no core, duplicando o que `talune-audio/apple/secret` já faz, e arrasta dependência de plataforma para os cinco alvos do núcleo. Rejeitar.

## Desenho (opção B)

```text
MacEngine::start (engine/src/mac.rs, cfg macos)
  └─ SecretVault::open (talune-audio-apple secret)
       └─ MacVaultBridge: talune_api SecretStore
            └─ Auth::new(config, bridge)
```

Bridge traduz `Secret`/`SecretError` para `Result<Option<String>>` do core, com mensagens distintas para indisponível contra acesso negado, sem vazar código de SO nem conteúdo. `default_store()` continua existindo para CLI e testes, mas o app no Mac deixa de chamá-lo.

## Migração sem perder sessão

Ordem por conta (`tokens`, `lastfm.session`):

1. Ler conta antiga no service `Talune` via caminho atual.
2. Gravar valor lido no service `Talune/secrets` via `SecretVault`.
3. Reler do novo service e comparar; só então apagar a conta antiga no service `Talune`.
4. Se a leitura nova falhar, manter a antiga e abortar com erro visível, nunca apagar.

Primeiro `start` após update faz isso uma vez; log registra `migrado` ou `mantido` sem valor. Sessão gravada pelo CLI continua válida porque o formato (`VaultTokens` JSON em `store.rs`) não muda, só o service.

## Erro não-opaco

Hoje `load` colapsa tudo em `Ok(None)` (`secret.rs:30-36`) e `start` colapsa tudo em deslogado (`mac.rs:45-58`). Depois:

- sem item: `Ok(None)`, segue deslogado silencioso como hoje;
- acesso negado ou cofre indisponível: `Err` com mensagem curta (`cofre indisponível`, `acesso negado ao cofre`), `eprintln` distinto e DTO de status sinalizando relogin necessário, sem conteúdo de segredo;
- `save`/`clear` propagam `Err` em vez de engolir; UI exibe falha de gravação em vez de fingir sessão salva.

Detalhe de desenho: `SecretError` hoje é opaco de propósito (`store.rs:33-42`, teste `:251-255`). A distinção negado contra indisponível precisa de variante nova ou código tipado no crate de segredo, decidida com o dono sem quebrar o invariante de erro opaco do `talune-audio`.

## Tech Stack

Rust no engine do cliente (`talune-client/engine`, `cfg(target_os = "macos")`), `talune-audio-apple` secret com `security-framework`, trait `SecretStore` de `talune-api`. Sem comando Tauri novo, sem DTO novo, sem WebView tocando segredo.

## Commands

```powershell
cd talune-client/engine
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cd ../../../talune-audio/apple
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Gate macOS valida `MacEngine::start` com sessão real migrada. Gate Windows não compila este caminho.

## Project Structure

`talune-client/engine/src/mac.rs`: bridge + `start` injetando cofre nativo, mais rotina de migração de service executada uma vez. `talune-audio/apple/secret/src/store.rs`: eventual variante de erro para acesso negado. `talune-core`: nenhum código novo; `secret.rs` segue para CLI e plataformas sem cofre nativo.

## Code Style

Sem comentário novo. Bridge fina como a do Windows, sem `match` de domínio, sem `unwrap`/`panic` em produção, sem segredo em log ou erro.

## Testing Strategy

- Os 5 testes de `talune-audio/apple/secret/src/store.rs:213-262` (round-trip, sanitização, thread dedicada, erro opaco, ausente com clear idempotente) só rodam no macOS. Gate relatado pelo dono em 2026-11-09 neste Mac: fmt, build `--release` e clippy `-D warnings` verdes no workspace `talune-audio/apple`, 13 testes de apple-audio e os 5 do Keychain verdes.
- Novo teste no engine mac (só `cfg macos`): migração lê-antigo, grava-novo, apaga-antigo; falha no meio preserva o antigo.
- Novo teste de erro: acesso negado não vira `Ok(None)` nem sessão vazia silenciosa.
- Manual no Mac: app logado antes do update segue logado depois; `ps` durante login não mostra segredo; revogar acesso ao item no Keychain gera aviso visível, não deslogado mudo.

## Boundaries

- Always: spec antes de código, segredo nunca em argv/log/DTO/WebView/fixture/doc, erro sem conteúdo de segredo, status e rota atualizados.
- Ask first: mudar assinatura de `SecretStore`, adicionar variante de erro no cofre, apagar item antigo do Keychain, nova dependência no engine.
- Never: catálogo/auth/fila/decode no cliente, mapear método do wire no root, copiar `labs/refs` ou arquivados, `security` com segredo em argv em código novo, GPL/AGPL no binário.

## Success Criteria

- Nenhum caminho do app no Mac passa segredo em argv; `save` usa `security-framework` via `SecretVault`.
- Sessão gravada pelo CLI abre válida após a migração; item antigo removido só após releitura igual.
- `load` distingue sem-item de acesso-negado; acesso negado gera erro visível, não `Ok(None)` silencioso.
- `secret.rs` do core fora do caminho do app no Mac; engine mac injeta bridge como o Windows.
- Gate fmt, clippy e test verdes nas árvores `talune-client/engine` e `talune-audio/apple`; 5 testes do cofre verdes no macOS.

## Open Questions

1. Service novo `Talune/secrets` confirmado, ou manter `Talune` para evitar migração?
2. Erro de acesso negado pode ganhar variante tipada no cofre sem quebrar o invariante de erro opaco do `talune-audio`?
3. Migração apaga o item antigo automaticamente ou mantém por uma versão com aviso?
4. `default_store()` no core perde o ramo macOS agora ou só quando o CLI deixar de usá-lo?
5. Dono aprova a opção B e a janela de rollout no Mac com sessão real?
