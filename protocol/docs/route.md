# Rota do Protocolo

Atualizado em 2026-10-27.

## 1. Fase

Contrato v1 definido, com schema, fixtures e testes.

## 2. Próximos passos

1. Validar fixtures contra o JSON Schema no CI.
2. Publicar cliente fake em Rust.
3. Gerar tipos UniFFI para Swift e Kotlin.
4. Definir matriz de compatibilidade core x app.
5. Congelar v1 antes da primeira UI.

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
