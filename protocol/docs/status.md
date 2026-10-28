# Status do Protocolo

Data: 2026-10-27.

## Feito

- Envelope v1 em Rust.
- Schema JSON v1.
- Fixtures de hello, request, response e event.
- Testes de roundtrip, compatibilidade, campo desconhecido e resposta.
- CI em Ubuntu e Windows.

## Não feito

- Validação de schema por cliente.
- Cliente fake compartilhado.
- Testes de frame > 8 MiB.
- Tipos UniFFI.
- Compatibilidade retroativa automatizada.

## Pendências

- Validar fixtures no CI com JSON Schema.
- Adicionar changelog por versão.
- Definir matriz de compatibilidade core x app.
