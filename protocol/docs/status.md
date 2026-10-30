# Status do Protocolo

Data: 2026-10-28.

## Feito

- Contrato v1.2: `auth.status`, evento `playback.denied`, `Quality`/`DenialReason`/`AuthState`.

- Envelope v1 em Rust.
- Schema JSON v1.
- Fixtures de hello, request, response e event.
- Testes de roundtrip, compatibilidade, campo desconhecido e resposta.
- Fixtures validados contra o JSON Schema no CI.
- CI em Ubuntu e Windows.
- Protocolo v1.1 (`PROTOCOL_MINOR` = 1), aditivo.
- Payloads tipados no módulo `payloads`, com `Event::with_payload` e `Event::payload`.
- Eventos `output.fallback`, `device.lost` e `device.recovered`.
- Códigos `device_disconnected`, `device_busy`, `device_not_found`, `format_unsupported` e `decode_failed`.
- Fixtures de track.started, output.fallback, device.lost, device.recovered e response de erro de device.
- Schema valida `params` de track.started e dos três eventos novos.
- 15 testes de contrato.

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
