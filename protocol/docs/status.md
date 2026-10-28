# Status do Protocolo

Data: 2026-10-28.

## Feito

- Envelope v1 em Rust.
- Schema JSON v1.
- Fixtures de hello, request, response e event.
- Testes de roundtrip, compatibilidade, campo desconhecido e resposta.
- Fixtures validados contra o JSON Schema no CI.
- CI em Ubuntu e Windows.

## Não feito

- Validação de schema por cliente.
- Cliente fake compartilhado.
- Testes de frame > 8 MiB.
- Tipos UniFFI.
- Compatibilidade retroativa automatizada.

## Pendências

- Adicionar fixture para cada método implementado.
- Adicionar changelog por versão.
- Definir matriz de compatibilidade core x app.
