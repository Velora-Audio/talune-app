# Incorporação TIDALGPUI → Talune e Limpeza de Repos Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Incorporar ao talune-core/talune-protocol as funções que o crate `tidal` e o app TIDALGPUI têm e o Talune não tem (letras, playlist_edit, activity, account, upload, download, eventos, fila rica, crossfade/EQ) — por adaptação, não por absorção —, expor os recursos como seções Svelte no talune-app, e só então arquivar/excluir os repos incorporados. O TIDALGPUI é um projeto irmão independente (skin TIDAL, sem skin Talune): não é dependência do Talune, não é absorvido por ele e não entra na limpeza.

**Architecture:** Núcleo antes de UI, sempre pela fronteira oficial: DTO de fio novo nasce no talune-protocol (tag versionada), lógica HTTP/DSP nasce no talune-core (talune-api/playback/player/library/dispatch), o talune-app consome por pin de tag git e só escreve Svelte/Tauri. Nenhum código GPUI é portado; comportamento é reimplementado a partir dos testes do TIDALGPUI.

**Tech Stack:** Rust (cargo, tokio, reqwest), talune-protocol (wire 1.x), Svelte 5 + Tauri 2, GitHub Actions, tags git como distribuição.

**Spec:** Auditoria Workflow Wonder de 2026-12-06 (8 agentes, com crítico adversarial) — vereditos e mapa incorporados neste plano; repositórios em `/home/gusmunix/Developer/Velora Audio/`.

## Global Constraints

- Fonte da verdade é o GitHub; consumo entre repos só por `{ git, tag, version }` com `Cargo.lock` travando o hash. Nada de `path` entre repos, nada de sync de branch.
- Licença de tudo: FSL-1.1-ALv2 (`license = "FSL-1.1-ALv2"`), titular Gustavo Muniz Macedo.
- Wire do protocol: major 1 é compatível (`is_compatible_with`); bump de minor por fatia, nunca quebrar payload existente sem fixture de compat.
- Fronteiras: protocol não conhece HTTP nem UI; core não conhece UI; app não implementa catálogo/auth/fila/decode.
- Testes portados do TIDALGPUI (`test_server.rs` fake) são a prova; conta TIDAL real só entra no smoke final, nunca no CI.
- Cada release de crate: CI do repo verde (fmt, clippy `-D warnings`, test) antes da tag; bump de pin no app é atômico (raiz + `client/src-tauri` + lock no mesmo commit).
- `/tmp/velora-audio` é só para `target/` de build; prompts e logs de tarefa são apagados após revisão.

## Review Focus

- Playlist com ETag desatualizado (412) deve fazer retry/refetch, nunca sobrescrever a playlist do usuário.
- Upload interrompido no meio (rede cai) não pode deixar release/track órfão visível na conta.
- Letra sincronizada ausente (404 no TIDAL e no LRCLIB) mostra estado vazio, nunca trava a tela Tocando Agora.
- Fila com faixas duplicadas: reorder/remove/insert-next agem sobre a ocorrência certa, não sobre o id.
- Play-report com token expirado renova uma vez e desiste sem loop; fila de eventos offline não cresce sem teto.

---

### Task 1: Baseline e decisão DTO (Fase 0)

**Files:**
- Create: `velora-audio/docs/superpowers/matriz-tidal-core.md`
- Inspect: `TIDALGPUI/crates/model/src/` (Track/Album/Shelf/Page — nunca inspecionado)

**Interfaces:**
- Produces: decisão escrita "tipos TIDAL vivem em talune-api; protocol só ganha payload de fio" (ou o contrário, com justificativa) — todas as Tasks 2–5 consomem esta decisão.

- [ ] **Step 1:** Inventariar método a método `tidal → talune-api/dispatch/Tauri/rota` na matriz, incluindo `save_later` (fio já existe em `talune-protocol/src/lib.rs:369-371`; o buraco é o dispatch `unsupported_reason` em `talune-engine-dispatch/src/lib.rs:801-807`).
- [ ] **Step 2:** Ler `TIDALGPUI/crates/model` e decidir o destino dos DTOs; registrar na matriz.
- [ ] **Step 3:** Registrar `git rev-parse main develop staging` dos 11 repos no GitHub (remoto, não clone local desatualizado).
- [ ] **Step 4:** Commit da matriz no velora-audio.

### Task 2: Protocol v1.26 — métodos novos (Fase 1)

**Files:**
- Modify: `talune-protocol/src/lib.rs` (methods/payloads, `PROTOCOL_MINOR 25→26`)
- Modify: `talune-protocol/schema/v1/message.schema.json`, `talune-protocol/fixtures/`, `talune-protocol/src/fake.rs`

**Interfaces:**
- Produces: `playlist.{create,update,delete,add,remove,reorder,cover}`, `favorites.*`, `folders.*`, `account.*`, `activity.*`, `uploads.*`, `downloads.*` com payloads tipados conforme a decisão da Task 1. Save-later **não** ganha método novo (já existe).

- [ ] **Step 1:** Escrever fixtures + teste de contrato falhando para `playlist.create` no padrão `tests/contract.rs`.
- [ ] **Step 2:** Rodar `cargo test -p talune-protocol` e ver falhar.
- [ ] **Step 3:** Implementar método/payload/schema até passar; repetir por família (favorites/folders, account/activity, uploads/downloads).
- [ ] **Step 4:** `cargo test` + `cargo test --features fake` + clippy verdes; commit; tag `v1.26.0`; push.

### Task 3: Core — playlist_edit, folders e save-later funcional (Fase 2a)

**Files:**
- Create: `talune-core/crates/talune-api/src/playlist.rs`, `talune-core/crates/talune-api/src/collection.rs`
- Modify: `talune-core/crates/talune-engine-dispatch/src/lib.rs:801-807` (ligar save-later/purchases)

**Interfaces:**
- Consumes: métodos da Task 2. Produces: `create_playlist`, `add_tracks`, `remove_tracks`, `reorder_tracks`, `update_playlist`, `delete_playlist`, `set_playlist_cover` com ETag, portados de `TIDALGPUI/crates/tidal/src/playlist_edit.rs:71-406` e testes `:636-1223`.

- [ ] **Step 1:** Portar os testes do `playlist_edit` para o `test_server` fake e vê-los falhar.
- [ ] **Step 2:** Implementar o mínimo até passar, incluindo retry em 412 (Review Focus).
- [ ] **Step 3:** Ligar o dispatch de save-later/purchases à API nova (sem método novo no protocol).
- [ ] **Step 4:** CI do core verde; commit; tag `talune-core v1.3.0`; push.

### Task 4: Core — account, activity, lyrics tipado, pages (Fase 2b)

**Files:**
- Create: `talune-core/crates/talune-api/src/account.rs`, `activity.rs`, `lyrics.rs`
- Modify: `talune-core/crates/talune-api/src/v1.rs:514` (lyrics `Value` → tipado), `catalog.rs` (shelves/bio tipados, `feed` mark_seen)

**Interfaces:**
- Produces: `session/me/subscription`, `activity_timeline/top_artists`, `Lyrics{lines,synced,provider}` com `parse_lrc` + LRCLIB com cache (de `TIDALGPUI/crates/tidal/src/lyrics.rs:20-46` e `crates/app/src/lyrics.rs:419-481`, só o núcleo).

- [ ] **Step 1:** Teste falhando de `parse_lrc` (multi-stamp, linha vazia = pausa) portado do TIDALGPUI.
- [ ] **Step 2:** Implementar lyrics tipado + fallback LRCLIB com cache em disco; 404 nos dois → `None` (Review Focus).
- [ ] **Step 3:** Portar account/activity/pages com testes de parse DTO.
- [ ] **Step 4:** CI verde; commit; tag `talune-core v1.3.1`; push.

### Task 5: Core — upload, download, eventos e engine (Fase 2c)

**Files:**
- Create: `talune-core/crates/talune-api/src/upload.rs`, `events.rs`
- Modify: `talune-playback` (download_range/offline, fila rica), `talune-player` (crossfade, EQ, limiter, adaptive), `talune-library` (DownloadStore/jobs, Saved por conta)

**Interfaces:**
- Produces: upload com presigned PUT, downloads offline com jobs, `post_event_batch` (ec.tidal.com) com fila persistida, `Queue` rica (BlockedSet, autoplay, insert-next, reorder de upcoming), buffer 20–500 ms configurável. UI de equalizer/downloads **não** entra aqui.

- [ ] **Step 1:** Portar `test_server.rs` (643 linhas) como harness e os testes de upload/download; ver falhar.
- [ ] **Step 2:** Implementar por fatias testáveis (upload → download → eventos → fila/DSP), um commit por fatia.
- [ ] **Step 3:** CI do core (+ audio, se tocar saída) verde; commit; tag `talune-core v1.4.0`; push.

### Task 6: App sobe os pins (Fase 3)

**Files:**
- Modify: `labs/talune-app/Cargo.toml:20-23`, `labs/talune-app/client/src-tauri/Cargo.toml:22,35,51`, `labs/talune-app/Cargo.lock`

- [ ] **Step 1:** Bump atômico protocol `v1.26.0` + core `v1.3.x`/`v1.4.0` e lock.
- [ ] **Step 2:** CI do app verde (frontend, fmt, clippy, test, cargo deny, check-layers).
- [ ] **Step 3:** Commit + PR para `main`; merge com CI verde nos 3 OS.

### Task 7: UI sem crate (Fase 4, condicional)

**Files:**
- Modify: `labs/talune-app/client/src/routes/`, `client/src/lib/ipc/commands.ts` (só wrappers já despachados)

**Interfaces:**
- Consumes: apenas `catalog_*`, `collection_mixes`, `collection_feed` já existentes. **Vedado:** save-later, compras e qualquer botão cujo método não exista (stub `801-807`).

- [ ] **Step 1:** Para cada seção nova, teste de rota (`*.test.ts`) falhando.
- [ ] **Step 2:** Implementar a seção Svelte mínima; `npm run check && npm run test && npm run build` verdes.
- [ ] **Step 3:** Commit por seção.

### Task 8: UI com crate (Fase 5)

**Files:**
- Create: rotas `PlaylistEdit`, `Uploads`, `Conta`, `Atividade`, `Letras` em `labs/talune-app/client/src/routes/`
- Modify: `labs/talune-app/client/src/lib/ipc/commands.ts`, `labs/talune-app/client/src-tauri/src/commands/mod.rs`

- [ ] **Step 1:** Wrappers IPC + comandos Tauri por recurso, com teste.
- [ ] **Step 2:** Rotas Svelte consumindo os wrappers; vitest + `cargo test -p talune-client` verdes.
- [ ] **Step 3:** Smoke manual com conta TIDAL real (login, criar playlist, letra sincronizada, upload pequeno) — único passo com conta real.
- [ ] **Step 4:** Commit + PR; merge com CI verde.

### Task 9: Limpeza de repos (Fase 6)

**Files:**
- Modify: README de arquivamento em cada repo afetado

- [ ] **Step 1:** `velora-audio`: confirmar no GitHub que o conteúdo vive no talune-app (ancestral `b50b715`, 492/504 blobs idênticos) e excluir o repo.
- [ ] **Step 2:** `talune-android`: decidir destino das specs (`docs/specs/media3|phone|tv|playback-service`, ADR 0001) — mover para `talune-core/docs` ou aceitar a perda registrada; só então excluir/arquivar.
- [ ] **Step 3:** Arquivar (não excluir) `talune-client`, `talune-apple`, `talune-windows` — apple/windows só viram EXCLUIR com confirmação explícita do dono de abandonar SwiftUI/WinUI.
- [ ] **Step 4:** TIDALGPUI: **fora da limpeza.** Projeto irmão independente (skin TIDAL), mantido ativo por conta própria; as Tasks 3–5 apenas adaptam funções dele como referência. Nenhum passo de arquivar/excluir se aplica, e nada no Talune pode depender dele (nem ele do Talune).
- [ ] **Step 5:** `talune-design`: manter ativo; versionar `generators/gen_css.py` e fazer backport do token `--tl-size-player-blur` antes de qualquer sincronização de tokens.
