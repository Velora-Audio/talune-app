# Implementation Plan: develop vira main (Talune 0.1)

Canônicos: `labs/TAURI-SVELTE-LABS/PLANO-CLIENT-0.1.md` + `labs/TAURI-SVELTE-LABS/PLANO-DISPATCH.md`.
Este arquivo é só índice de execução, não terceiro plano.

## Overview
Fechar a `develop` como candidata a `main`. O buraco central é backend sem executável: `taluned-win.exe` não existe na topologia nova, o sidecar rejeita domínio, e o transporte tem 4 GRAVES reproduzidos. Depois vêm auth, contrato e UI. Nada da `main` antiga é tocado; ela é só controle.

## Architecture Decisions
- Composition root fino no `talune-client`, sem mapear domínio (ADR 0004).
- Dispatch portátil no `talune-core`, sem `cfg(target_os)` e sem `talune_api` na árvore.
- Adapter `PcmFormat` ↔ `AudioFormat` mora no root, não no áudio nem no core.
- `probe` escolhe parser por `manifest_mime_type`; BTS e DASH coexistem.
- Hi-res é disponibilidade da versão servida, não teto de token neste client.

## Task List

### Phase 1: Backend executável
- [x] Task 1: `taluned-win` composition root (talune-client#5)
- [x] Task 2: Porta `DomainHandler` no sidecar (2D)
- [x] Checkpoint: pipe abre, `status` via dispatch responde snapshot exato

### Phase 2: Transporte
- [x] Task 3: `open`/`subscribe` surdos, supervisor órfão, `close` sem dreno (talune-core#24)
- [x] Task 4: Fake substituído por teste contra `serve()` real (talune-core#25)
- [x] Checkpoint: reconnect com snapshot, zero órfão, dreno completo (10k é número do spike S4, não meta deste checkpoint)

### Phase 3: Auth + contrato
- [x] Task 5: Sessão zumbi, `client_id`, `verification_uri` (talune-core#23)
- [x] Task 6: Q12 tipos params + Q2 seed `random` + `seq` filtrado + `quality_tier` (talune-protocol#12)
- [x] Checkpoint: gate verde + `probe` DASH real verde

### Phase 4: Shell + UI (comandos prontos; rotas NÃO INICIADAS sem mock escolhido)
- [x] Comandos Tauri sobre pipe real + fake atrás de flag (PR talune-client#8)
- [x] `externalBin` + `tauri build` GNU: exe + MSI + NSIS (PR talune-client#9)
- [ ] Task 7: 7 rotas com paridade (Onda 4)
- [ ] Task 8: S6 virtualização medida + mocks A/B com escolha do dono
- [ ] Checkpoint: login→playback, CSP limpa, escolha registrada (mock A/B do dono)

## Rulings (decisões tomadas no caminho; custo de errar entre parênteses)
- Opção A (decisão 3.4 do dispatch): `shuffle_tracks` migra para `talune-player`, playback reexporta (custo: reexport esquecido quebra build do playback)
- `seed = 0` paliativo para `random` sem `seed` no contrato; seed opcional recomendada para minor 13 (custo: ordem estável mas não aleatória por consulta)
- Q6: cliente `minor >= 9` exigido, sem adaptação de payload (custo: cliente antigo quebra em método novo)
- Q4: `with_library(path)`, `dirs` fora do dispatch (custo: cada consumidor abre o banco do seu jeito)
- Q1 leitura conservadora + Q9 wire-only: dispatch nunca toca `find_desktop_token`, `webbrowser`, `stdin` (custo: fluxos desktop legados ficam no CLI)
- `set_queue` mesmo com fila vazia no `unshuffle` — PENDENTE decisão do dono
- Rede de fallback: `NullHandler` mantém `unsupported_method` quando root não pluga handler (custo: zero)

### Phase 5: Release (resto — build pronto, falta assinar/publicar)
- [x] `tauri build` GNU com `externalBin` (PR talune-client#9): exe + MSI + NSIS
- [ ] Updater + assinatura + migração settings + deep link
- [ ] `tauri build` validado por extração/instalação (sidecar provado via `7z l`)

### Phase Mac: paridade primeira classe (código mergeado; prova em hardware pendente)
- [x] Task 10: runbook S5 + script de coleta (PR talune-audio#6)
- [x] Task 11: Keychain (PR talune-audio#7; gate macOS pendente de runner)
- [x] Task 12: CI macOS core + check aarch64 (PR talune-core#31; primeiro run decide)
- [x] Task 13: root macOS in-process (PR talune-client#10; fiação src-tauri pendente)
- [x] Checkpoint: código no gate igual ao Windows; prova em hardware pendente do dono

## Risks and Mitigations
| Risk | Impact | Mitigation |
|------|--------|------------|
| Sidecar sem `main`, root sem `[[bin]]` | High | Package próprio, sem `tauri-build` junto |
| `tokio full` via dev-deps esconde feature | Med | `cargo build --release` no gate de todo repo |
| Sessão 0 sem áudio | Med | Áudio real só na sessão do usuário |
| Doc contra código (4ª ocorrência) | Med | Código vence; corrigir doc no mesmo commit |

## Open Questions
- [x] Corte do root: monta `Player` real ou fino puro? → real, com TidalResolver (PR #7)
- Encerramento: `SessionCommand::Shutdown` ou observar pipe fechar?
- `DegradeReason` com `#[non_exhaustive]` antes de 1.0?
- Versão e tag da release: decisão do dono.

## Fase Login Client (aditivo, spec tasks/spec-tidal-login.md aprovada)

Premissa do dono: login funciona no core/protocol; portátil fica no core/protocol/design, client só recebe.

Decisões:
- Shell expõe intenção 1:1 do wire (`auth.login`, `auth.complete`, `auth.logout`; `auth.status` já existe como `auth_status`).
- DTO sem segredo: `login_id`, `flow`, `user_code`, `verification_uri`, `expires_in`, `interval`; nunca `device_code`, token, URL assinada.
- Tela só mostra estado; sem `auth-implementation-patterns` no client; sem `svelte-runes`.
- `displayName` segue `None` até core entregar campo tipado; campo ausente desabilita controle (R5).

Tarefas (detalhe em tasks/todo.md, Fase 8):
- L1: shell `auth_login` + capability + fake + teste.
- L2: shell `auth_complete` + `auth_logout` + DTO sem segredo.
- L3: wrappers `commands.ts`/`types.ts` + `boundary.test.ts`.
- L4: `Auth.svelte` com estados pendente/logado/erro/expirado + fiação `ContaNav`.

Riscos:
| Risco | Impacto | Mitigação |
|---|---|---|
| `displayName` nulo confunde | Baixo | texto neutro + controle desabilitado sem campo |
| `expires_in` estoura sem polling | Médio | prazo visual + reemissão via novo `auth.login` |
| capability faltando bloqueia comando | Médio | `build.rs` + `allow-*` no mesmo commit, teste fake |

Paralelização: L1→L2 sequenciais (mesmo `mod.rs`); L3 após L1/L2 (contrato DTO); L4 após L3. Docs/status no mesmo commit de cada fatia.
