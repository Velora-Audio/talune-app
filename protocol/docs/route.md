# Rota do Protocolo

Atualizado em 2026-11-26.

## 1. Fase

Wire v1.25 (crate 1.1.0), com schema, fixtures por método e evento e
`FakeDaemon`. O contrato é único; o cliente é um só, Svelte 5 com runes sobre
Tauri 2, em cinco alvos: Windows 11, macOS 13+, Android, iOS 16.4+ e Android TV.

O transporte do engine vive em `core/crates/talune-engine-pipe`; o despacho de
domínio portátil está implementado em
`core/crates/talune-engine-dispatch` e o composition root em `client/`. O
`audio/` serve o pipe e o áudio nativo. Não há FFI nem `talune-ffi`.

## 2. Próximos passos

1. Rodar a matriz de conformidade do core contra os fixtures e o `FakeDaemon`
   no CI consolidado.
2. Manter o cross-check Android/iOS e o gate MSVC/macOS verdes.
3. Publicar o próximo release com a tag única do monorepo; a tag é do dono.
4. Evoluir a wire só com spec, fixture e compatibilidade minor.

## 3. Critério para congelar

- Todo método implementado tem fixture.
- Todo erro tem código estável.
- Nenhum enum fechado no wire format.
- Core, áudio e cliente passam nos mesmos fixtures.
- Changelog atualizado e tag criada pelo dono.

## 4. Invariantes

- Minor adiciona; major quebra.
- Campo desconhecido é ignorado.
- Resposta tem resultado ou erro, nunca os dois.
- `response.method` e `event.seq` são opcionais.
- Nenhum token ou URL assinada no payload.
