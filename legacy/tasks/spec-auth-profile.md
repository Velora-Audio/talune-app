# Spec: Profile do usuário no login (perfil completo, aditivo)

## Esclarecimento sobre o auth (pergunta do dono)

O login já funciona e continua intacto: fluxo device/external, `LoginManager`,
refresh, dispatch `auth.status/login/complete/logout`, wire `1.13`. Nada disso
muda. A única mudança é ADITIVA: campos opcionais novos em `AuthState` para
carregar os dados do usuário logado. Cliente antigo ignora, teste antigo passa,
nenhum comportamento existente muda. Por isso é MINOR (`1.13→1.14`), não rework.

## Veredito da investigação

- Core: sem profile. `LoginStatus { logged_in, pending }` (`manager.rs:19-22`), `state_of()` fixa `tier: None, expires_at: None`, grep de `display_name|avatar|UserProfile|users/me` em `crates/` retorna zero. Só existe `V2Client::user(id)` cru sem DTO.
- Protocolo: sem profile. `AuthState { logged_in, tier?, expires_at?, country?, pending? }` (`src/lib.rs:808-819`), wire `1.13`. Nenhuma fixture com dado de usuário.
- Labs (só permissivas, sem copiar código): TIDAL v2 `GET /users/{id}` com `id=me`, escopos `r_usr` + `user.read`. Campos: `username` (obrigatório), `firstName`/`lastName` (opcionais), `email`/`emailVerified` (opcionais), `country`, `developerAccessTier`, relação `artist`. Sem avatar, sem `displayName`, sem plano no `/users` — plano circula via headers de assinatura/playback. Avatar de usuário não tem fonte; UI usa inicial.
- Bloqueados por licença (não tocar): 6 GPL-3.0, 1 BUSL-1.1, 1 proprietário, 3 sem licença.

## Capability Map (estende spec-tidal-login)

| Module id | Responsabilidade | Depende de |
|---|---|---|
| contrato-profile | `AuthState.profile?` (`UserProfile` tudo-opcional), MINOR `1.13→1.14`, fixtures fictícios | — |
| nucleo-profile | `UserProfile` em `talune-api`, `GET users/me`, preencher/limpar no `LoginManager` + dispatch | contrato-profile |
| shell-profile | `AuthStatus.profile` real (hoje `display_name: None`), sem segredo | nucleo-profile |
| tela-profile | `ContaNav`: logada mostra avatar com inicial + nome; deslogada mostra Entrar | shell-profile |

Build order: contrato-profile → nucleo-profile → shell-profile → tela-profile

## Objective

Ao logar, o botão Entrar some e a barra mostra o profile. Por via das dúvidas,
o contrato já carrega TODOS os dados do usuário logado (struct opcional), e a
tela usa o que precisa hoje (nome + inicial). Sucesso: `auth.status` logado
traz `profile`, tela exibe nome, sem nome o controle desabilita (R8).

## Struct proposta (tudo opcional, serde default)

```rust
pub struct UserProfile {
  pub username: Option<String>,
  pub first_name: Option<String>,
  pub last_name: Option<String>,
  pub display_name: Option<String>,
  pub email: Option<String>,
  pub email_verified: Option<bool>,
  pub artist_id: Option<String>,
}
// AuthState ganha:
pub profile: Option<UserProfile>,
```

Fora de escopo de propósito: user_id numérico interno (core usa, não expõe),
tokens, avatar remoto (sem fonte), plano (via headers, outra fatia).

## Regras de derivação (R2, core decide, UI não infere)

- `display_name`: `firstName + lastName` quando ambos existem, senão `username`, senão `None`.
- A inicial do avatar é formatação visual da UI sobre `display_name` (permitido), não campo.
- `email` cruza o wire como campo opcional por decisão do dono; a UI NÃO lê nem exibe email nesta fatia (só `display_name`). Se isso incomodar, o corte é remover `email` da struct antes da tag — dizer agora.

## Tech Stack

- Protocolo: `src/lib.rs` (`UserProfile`, `AuthState.profile?`, `PROTOCOL_MINOR`), `schema/v1`, `fixtures/`, Rust.
- Core: `talune-api` (struct + `GET users/me`), `LoginManager` (guardar/limpar profile com sessão/refresh/logout), `dispatch/src/auth.rs` (`state_of` propaga).
- Shell: `src-tauri/src/commands/mod.rs` + `engine.rs` (`AuthStatus.profile` real), capability já existe.
- Tela: `ContaNav.svelte` (avatar + nome), tokens `talune-design`, sem literal.

## Commands

```powershell
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
npm ci
npm run check
npm run test
npm run build
npm run lint:css
```

## Project Structure (arquivos a tocar)

```
talune-protocol/
  src/lib.rs                    UserProfile + AuthState.profile?, MINOR 13→14
  schema/v1/message.schema.json $defs/userProfile + authState.properties.profile
  fixtures/responses/auth.status.json, auth.complete.json
  fixtures/events/auth.changed.logged_in.json  (fictício: "Ouvinte Silva"/"ouvinte42")
  docs/specs/<data>-auth-user-profile.md, methods.md, versioning.md, status.md, CHANGELOG.md, Cargo.toml
talune-core/
  crates/talune-api/src/user.rs (novo) ou v2.rs  UserProfile + GET users/me
  crates/talune-api/src/auth/manager.rs          guardar/limpar profile
  crates/talune-engine-dispatch/src/auth.rs      state_of propaga profile
talune-client/
  src-tauri/src/commands/mod.rs, engine.rs       AuthStatus.profile real
  src/components/nav/ContaNav.svelte             avatar + nome, Entrar some logada
```

## Code Style

Rust: erro tipado, sem `unwrap()` em produção, sem comentário novo. Svelte: `<style>` scoped, classe em português, token ou `color-mix()`, `onclick`, snippet, `class` array/objeto. Sem `auth-implementation-patterns` e sem `svelte-runes` no client.

## Testing Strategy

- Protocolo: roundtrip com/sem `profile` e com profile parcial (só `username`), FakeDaemon, schema `string|null`.
- Core: `GET users/me` mockado (completo; só username; vazio → `profile: None`), `state_of` propaga, logout limpa, refresh mantém.
- Cliente: `vitest` (logada mostra nome/inicial, deslogada mostra Entrar; sem nome desabilita), `boundary.test.ts` estendido (sem token/device_code; email nunca renderizado), `svelte-check`, `lint:css`.
- Fixtures só com valor fictício, nunca dado real (regra do protocolo).

## Boundaries

- Always: spec curta no protocolo antes do código; bump MINOR com tag só do dono; consumidores na ordem protocol→core→audio→client; `hello.protocol.minor >= 14` para ler `profile`.
- Ask first: remover `email` da struct antes da tag se PII no WebView incomodar; pill de plano fica para depois.
- Never: fluxo de login existente muda (só adição); inferir nome na UI; copiar código de `labs/refs`; GPL/AGPL/BUSL/sem-licença no binário; segredo em fixture/log; fork local de tipo.

## Success Criteria

- [ ] `auth.status` logado traz `profile` completo mockado; parcial (só username) vira `display_name` do username; vazio vira `None` sem quebrar cliente antigo.
- [ ] `auth.changed` logged_in carrega profile; logout limpa.
- [ ] `ContaNav` logada: Entrar some, avatar com inicial + nome; deslogada: inverso.
- [ ] Nenhum teste/fixture de auth existente quebrou (adição pura).
- [ ] Gate verde nos três repos + `lint:css`; tag `1.14.0` só pelo dono.

## Open Questions

1. Manter `email`/`email_verified` no wire ou cortar antes da tag?
2. Pill de plano fica para depois (proposto: sim)?
3. Profile em memória de sessão ou também no cofre?
