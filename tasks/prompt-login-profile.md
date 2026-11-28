# Prompt: login TIDAL + profile do usuário no Talune

Cole este prompt em uma sessão nova com acesso aos repos em `D:\Velora Audio`.

## Contexto

Workspace `D:\Velora Audio` (meta-repo; produto em sub-repos independentes).
Ordem canônica: `talune-protocol` > `talune-core` > `talune-audio` > `talune-design` > `talune-client`.
Regra dura: portátil no core/protocol; client só recebe e exibe. UI não decide,
não infere campo, não guarda verdade. Sem segredo (token, JWT, `device_code`,
URL assinada, `client_secret`) no WebView, fixture, log ou doc. Sem copiar
`labs/refs` (só referência de comportamento; respeitar licenças permissivas).
Specs: `tasks/spec-tidal-login.md` (aprovada) e `tasks/spec-auth-profile.md`
(aprovada). Plano: `tasks/plan.md` (Fase Login Client) e `tasks/todo.md`
(Fases 8 e 9). Branch ativa no client: `fix/TAURI-SVELTE-sidebar-nav-lint`.

## O que já foi feito

- L1 (Fase 8): shell `auth_login` device + external com fake atrás de
  `TALUNE_FAKE=1` e DTO sem segredo. Commit `4fc6d6d` na branch
  `fix/TAURI-SVELTE-sidebar-nav-lint` (junto do fix de altura da barra, ainda
  não commitado: `BarraNav`, `BotaoHistorico`, `CampoBusca`, `ContaNav`).
  Gates verdes na época.
- P1 (Fase 9): `UserProfile` tudo-opcional + `AuthState.profile?`, wire
  `1.13→1.14`, schema, 3 fixtures fictícios, 5 testes novos, docs e crate
  `0.12.0`. Commit `b6d915b`, push feito, PR `talune-protocol#15` OPEN para
  `develop`. Fluxo de auth NÃO mudou (só adição). Sem tag (só o dono cria
  `v1.14.0`). Gates: fmt, clippy, test 186 passed, validate_fixtures 162 ok.

## O que fazer (nesta ordem)

1. L2: shell `auth_complete({login_id, callback_url})` + `auth_logout()`
   idempotente, DTO sem segredo (`talune-client/src-tauri`, mesma área de L1;
   sequencial, branch própria). Gate: `npm run test`, `cargo test` em
   `src-tauri`, `lint:css`.
2. L3: wrappers `src/lib/ipc/commands.ts` + `types.ts` + estender
   `boundary.test.ts`. Gate: `npm run check`, `npm run test`.
3. L4: `src/routes/Auth.svelte` (sai do placeholder; `user_code` /
   `verification_uri` como texto, estados com prazo) + fiação `ContaNav`.
   Gate: `check`, `test`, `build`, `lint:css`.
4. Após tag `v1.14.0` do dono: P2 (core: `GET users/me`, `LoginManager`,
   `state_of`), P3 (shell `AuthStatus.profile` real), P4 (ContaNav: Entrar some
   logada, avatar com inicial + nome; email nunca renderizado).
5. Cada fatia: commit atômico Conventional Commits, PR para `develop`, sem
   `--no-verify`, atualizar `docs/status.md` e `tasks/todo.md`.

## Skills e gates

- Shell Tauri: `tauri-development`, `rust-best-practices`, `rust-patterns`,
  `security-best-practices` + `test-driven-development` sempre.
- Svelte: `svelte-core-bestpractices`, `svelte5-best-practices`, `talune-css`,
  `modern-css`. Proibidos no client: `auth-implementation-patterns`,
  `svelte-runes`, Tailwind, cor/tamanho literal (só token).
- Gate client: `npm run check/test/build`, `lint:css`, Cargo
  `fmt --all --check`, `clippy --all-targets -- -D warnings`, `test`,
  `build --release`. `CARGO_TARGET_DIR` sem espaço se `windres` quebrar.
  `npm run build` antes de qualquer comando Cargo.
