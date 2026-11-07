# Spec: Login TIDAL pelo Talune

## Capability Map

| Module id | Responsabilidade | Depende de |
|---|---|---|
| contrato-auth | Métodos `auth.status/login/complete/logout`, evento `auth.changed`, fixtures, bump MINOR | — |
| nucleo-auth | `LoginManager`, PKCE/external/device, refresh, `SecretStore` nativo, `auth.cancel` se aprovado | contrato-auth |
| shell-auth | Comandos Tauri intenção 1:1, capabilities `allow-*`, DTO sem segredo | nucleo-auth |
| tela-auth | `Auth.svelte` exibe estado, `user_code`/`verification_uri` como texto | shell-auth |

Build order: contrato-auth → nucleo-auth → shell-auth → tela-auth

## Objective

Permitir login TIDAL no Talune desktop com PKCE e device-code para TV/catálogo.
Usuário cola URL ou digita `user_code`, vê estado pendente/logado/deslogado/falha,
e o core guarda tokens no cofre da plataforma. Sucesso: `auth.status` logado
após `auth.complete`, `auth.changed` emitido, tela mostra `displayName` sem
segredo no WebView.

## Assumptions

1. OAuth em `auth.tidal.com`, PKCE S256 para playback Hi-Res; device-code pode não entregar `HI_RES_LOSSLESS` (ref `hectmor__phonia`, confirmar no contrato).
2. Loopback `localhost:8765` é referência válida para desktop sem WebView (ref `frebergguru__tidal-playlist-editor`, MIT, só comportamento).
3. Wire atual `1.13`, crate `0.11.0`; mudança aditiva vira MINOR com spec aprovada; tag só dono cria.
4. `device_code`, `code_verifier`, token/refresh, JWT, URL assinada nunca cruzam WebView, fixture, schema, log ou disco fora do cofre.
5. `labs/refs` é só leitura e pode conter engenharia reversa; nada entra como cópia, só reimplementação independente.

## Tech Stack

- Protocolo: Rust, JSON Schema em `schema/v1`, fixtures em `fixtures/`.
- Core: Rust stable-x86_64-pc-windows-gnu, `talune-api` (PKCE, device, refresh single-flight), `talune-engine-dispatch` (`auth.status/login/complete/logout`), `SecretStore` injetado, cofre nativo em `talune-audio` (DPAPI) / Keychain/Keystore.
- Shell: Tauri 2, comandos em `src-tauri/src/commands/mod.rs`, lista em `src-tauri/commands.rs`, `allow-*` em `capabilities/main.json`.
- Tela: Svelte 5 runes, `svelte-spa-router`, CSS com tokens `talune-design`, sem Tailwind.
- Crates candidatos permissivos: `oauth-device-flows` (MIT/Apache, RFC 8628), `motosan-ai-oauth` (MIT, PKCE), `keyring` (MIT/Apache, cofre), `axum` (MIT, só loopback local). Evitar GPL/AGPL/sem-licença no binário.

## Commands

```powershell
# protocol / core
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test

# client
npm ci
npm run check
npm run test
npm run build
npm run lint:css
cd src-tauri
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

## Project Structure

```
talune-protocol/
  src/lib.rs              envelope, PROTOCOL_MAJOR/MINOR, auth methods/events/errors
  schema/v1/              message.schema.json (authState, authChallenge...)
  fixtures/requests|responses|events/  auth.status/login/complete/logout/changed
  docs/specs/             2026-10-31-auth-device-flow, 2026-11-01-auth-external
talune-core/
  crates/talune-api/src/auth.rs|device.rs|external.rs|manager.rs|secret.rs|store.rs
  crates/talune-engine-dispatch/src/auth.rs  AuthApi, state_of, failure
  docs/specs/auth.md|credentials.md|security.md
talune-client/
  src/routes/Auth.svelte  hoje placeholder, alvo da tela
  src/lib/ipc/commands.ts|types.ts  wrappers + DTOs
  src-tauri/src/commands/mod.rs|engine.rs  ponte engine, mapeamento logged_in
  src-tauri/commands.rs|build.rs|capabilities/main.json  lista fechada + allow-*
```

## Code Style

Rust: erro tipado, sem `unwrap()`/`panic!` em produção, sem comentário novo salvo protocolo complexo.
Svelte: `<style>` scoped, classe em português, valor visual só de token ou `color-mix()` sobre token, `onclick` não `on:click`, `{#snippet}` não `<slot>`, `class` com array/objeto.
Exemplo tela: `let { logada } = $props();` + `let estado = $derived(...)`, sem `$effect` para derivado.

## Testing Strategy

- Protocolo: teste de conformidade por fixture nova; schema valida `user_code` vazio só external, `login_id`+`callback_url` obrigatórios.
- Core: `rust-testing` + `test-driven-development`; casos device polling, PKCE state/code, refresh single-flight, `invalid_grant` perde sessão, 401/429 retry.
- Cliente: `vitest` para wrappers e ramificação `logada`; `boundary.test.ts` varre segredos e `{@html}`; `svelte-check` zero erro; `lint:css` limpo.
- Cobertura: sem segredo em fixture/log; `masked_secret()` em config.

## Boundaries

- Always: spec antes de código; fixture para mensagem nova; DTO sem segredo; campo ausente desabilita controle; atualizar `docs/status.md` + `CHANGELOG.md` em mudança de comportamento.
- Ask first: `auth.cancel` novo; loopback vs cola URL vs deep link `talune://`; escopos TIDAL e country default; remover token em uso; dependência nova sem checar licença; afrouxar CSP/capability.
- Never: fork local de tipo do protocolo; implementar auth na tela (só mostra estado); `device_code`/token/URL assinada no WebView; copiar código de `labs/refs`; commit segredo; GPL/AGPL no binário; comentário novo; push direto em `main`; `--no-verify`.

## Success Criteria

- [ ] `auth.login flow=device` devolve `user_code`, `verification_uri` https, `expires_in`, `interval`.
- [ ] `auth.login flow=external` devolve `verification_uri` PKCE S256 real, `user_code=""`, `interval=0`, `expires_in=300`.
- [ ] `auth.complete` com `login_id`+`callback_url` válidos vira `logged_in`; `auth.changed` emitido só em mudança.
- [ ] `auth.logout` idempotente, cancela pendente, sem evento se já deslogado.
- [ ] `auth.status` reflete cofre; tela exibe `displayName` ou desabilita controle sem campo.
- [ ] Gate verde nos três repos + `lint:css`; tag só pelo dono.

## Estado atual (evidência)

- Core tem PKCE loopback, external 2 etapas, device 2 etapas, `LoginManager`, refresh single-flight, `SecretStore` injetado. Falta: `auth.cancel` no dispatch, `tier`/`expires_at` em `state_of`, seleção de candidato, cofre nativo plugado no composition root.
- Protocolo tem `auth.status/login/complete/logout` + `auth.changed` na wire `1.13`. Falta: loopback/deep-link, cancel no meio de `complete`, TV playback.
- Cliente tem só `auth_status` (`signedIn`, `displayName=null`), `Auth.svelte` placeholder, `ContaNav` com entrar/avatar. Falta: comandos `auth_login_*`/`logout`, tela com estados.
- Labs: `tidal-sdk*` Apache-2.0 como contrato/comportamento; `phayes__tidalrs` MIT como modelo de tipos; loopback `:8765` como referência; device pode limitar Hi-Res.

## Open Questions

1. Desktop default: cola URL (atual v1.7) ou loopback `localhost:8765`?
2. TV sem navegador: device só catálogo basta nesta fatia?
3. `displayName` real já vem do core ou segue `null`?
4. Scopes TIDAL e country default quais?
5. `auth.cancel` entra nesta spec ou só `logout` cancela?
