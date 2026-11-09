# Rota do Protocolo

Atualizado em 2026-11-09.

## 1. Fase

Wire v1.19 (crate 0.17.0), com schema, fixtures por método e evento e
`FakeDaemon`. O contrato é único; o cliente é um só, Svelte 5 com runes sobre
Tauri 2, em cinco alvos: Windows 11, macOS 13+, Android, iOS 16.4+ e Android TV.

O transporte do engine vive no `talune-core` (`talune-engine-pipe`); o despacho
de domínio portátil vai para `talune-core/crates/talune-engine-dispatch`
(planejado) e o composition root para o `talune-client`. O `talune-audio` serve
o pipe e o áudio nativo. Não há FFI nem `talune-ffi`.

## 2. Próximos passos

1. Implementar `talune-engine-dispatch`, começando por `status` e `snapshot`.
2. Mover os adaptadores portáteis do engine arquivado para o dispatch, um método
   por vez, com testes.
3. Escrever o composition root do Windows no `talune-client` (`taluned-win`) e o
   root de mobile no plugin.
4. Adicionar a porta `DomainHandler` no servidor de sessão do `talune-audio`.
5. Rodar a matriz de conformidade do core contra os fixtures e o `FakeDaemon`.
6. Publicar o próximo release pela ordem do ADR 0003 da raiz; a tag é do dono.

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
