# Rota do Protocolo

Atualizado em 2026-10-31.

## 1. Fase

Contrato v1.4 definido, com schema, fixtures por método e evento e `FakeDaemon`.
A release é aditiva: `response.method`, `event.seq` e `status.seq` são
opcionais; nenhum campo v1.3 deixou de existir. `volume.set` e `previous`
entraram no wire, mas o engine ainda responde `unsupported_method`.

Histórico: v1.3 adicionou `buffering`; v1.2 adicionou `auth.status`,
`playback.denied`, qualidade e negação; v1.1 adicionou eventos e códigos de
device.

## 2. Próximos passos

1. Implementar no engine `volume.set`, `previous`, `auth.status` e
   `settings.get`/`settings.set`, devolvendo os erros tipados atuais até lá.
2. Adotar `response.method`, `event.seq` e `status.seq` no engine e no core.
3. Rodar a matriz de conformidade do core contra os fixtures e o `FakeDaemon`.
4. Definir o fluxo de `auth.login`/`auth.logout` antes de adicioná-los ao wire.
5. Criar `talune-ffi` e gerar bindings Swift/Kotlin a partir dele, não do
   protocolo ([ADR 0002](adr/0002-ffi-type-ownership.md)).
6. Congelar v1 antes da primeira UI.
7. Publicar a tag `v1.4.0` depois do review; o merge e o push para
   `origin/main` já foram feitos em 2026-10-31.

## 3. Critério para congelar

- Todo método implementado tem fixture.
- Todo erro tem código estável.
- Nenhum enum fechado no wire format.
- Core e apps passam nos mesmos fixtures.
- Changelog e tag assinados.

## 4. Invariantes

- Minor adiciona; major quebra.
- Campo desconhecido é ignorado.
- Resposta tem resultado ou erro, nunca os dois.
- `response.method` e `event.seq` são opcionais.
- Nenhum token ou URL assinada no payload.
