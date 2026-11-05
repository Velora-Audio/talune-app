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
- [x] Checkpoint: 10k requests, reconnect com snapshot, zero órfão

### Phase 3: Auth + contrato
- [x] Task 5: Sessão zumbi, `client_id`, `verification_uri` (talune-core#23)
- [x] Task 6: Q12 tipos params + Q2 seed `random` + `seq` filtrado + `quality_tier` (talune-protocol#12)
- [x] Checkpoint: gate verde + `probe` DASH real verde

### Phase 4: Shell + UI
- [ ] Task 7: Comandos Tauri por domínio + eventos, 7 rotas com paridade
- [ ] Task 8: S6 virtualização medida + mocks A/B com escolha do dono
- [ ] Checkpoint: login→playback com fake, CSP sem wildcard

### Phase 5: Release
- [ ] Task 9: `tauri build` com bundler + migração settings + docs
- [ ] Checkpoint: instalador instala, gate 5 repos verde

### Phase Mac: paridade primeira classe
- [ ] Task 10: CoreAudio 10 min + troca + hog em macOS real
- [ ] Task 11: Keychain (paridade DPAPI)
- [ ] Task 12: CI macOS + targets Apple + assinatura
- [ ] Task 13: root macOS in-process
- [ ] Checkpoint: Mac toca, assina e passa no gate igual ao Windows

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
