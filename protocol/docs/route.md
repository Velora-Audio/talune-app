# Rota do Protocolo

Atualizado em 2026-10-28.

## 1. Fase

Contrato v1.3 definido, com schema, fixtures e testes. Fixtures validados contra
o schema no CI. v1.3 adiciona o campo opcional `buffering` em `playback.state` e
no snapshot de `status`; v1.2 adiciona `auth.status`, `playback.denied` e os
tipos de qualidade e negação; v1.1 adiciona eventos e códigos de device e
payloads tipados, sem quebra.

## 2. Próximos passos

1. Adicionar fixture para cada método implementado.
2. Publicar cliente fake em Rust.
3. Gerar tipos UniFFI para Swift e Kotlin.
4. Definir matriz de compatibilidade core x app.
5. Congelar v1 antes da primeira UI.
6. Executar tasks 1–7 do plano v1.4 (auditoria em `docs/specs/2026-10-31-protocol-audit.md`).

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
- Nenhum token ou URL assinada no payload.
