# Status do Protocolo

Data: 2026-10-31.

## Feito

- Envelope v1 em Rust.
- Schema JSON v1.
- Fixtures de hello, request, response e event.
- Testes de roundtrip, compatibilidade, campo desconhecido e resposta.
- Fixtures validados contra o JSON Schema no CI.
- CI em Ubuntu e Windows.
- Protocolo v1.2 (`PROTOCOL_MINOR` = 2), aditivo: `auth.status` e `playback.denied`.
- Protocolo v1.3 (`PROTOCOL_MINOR` = 3), aditivo: campo opcional `buffering` em `playback.state` e no snapshot de `status`.
- Payloads tipados no módulo `payloads`, com `Event::with_payload` e `Event::payload`.
- Eventos `output.fallback`, `device.lost` e `device.recovered`.
- Códigos `device_disconnected`, `device_busy`, `device_not_found`, `format_unsupported` e `decode_failed`.
- Fixtures de track.started, output.fallback, device.lost, device.recovered e response de erro de device.
- Fixtures de `playback.state` com e sem `buffering`.
- Schema valida `params` de track.started, output.fallback, device.lost, device.recovered e playback.state.
- Schema exige `status` em `playback.state`, igual ao Rust.
- Códigos de qualidade e negação abertos no wire (string extensível + parse leniente); valor desconhecido é preservado.
- Fixture de `playback.denied` com `reason` desconhecido.
- Fixtures validados recursivamente no CI via `scripts/validate_fixtures.py`.
- Auditoria 2026-10-31 em `docs/specs/2026-10-31-protocol-audit.md`; plano v1.4 com gates e `required` corrigidos.
- 26 testes de contrato.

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
