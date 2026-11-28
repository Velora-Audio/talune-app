# Talune Protocol

Contrato versionado entre o core, o áudio e o cliente Talune. Esta é a área
`protocol/` do monorepo e não contém regra de negócio, áudio ou UI.

## Conteúdo

| Caminho | Papel |
| --- | --- |
| `src/lib.rs` | tipos Rust do envelope, versão, métodos, eventos e erros |
| `schema/v1` | JSON Schema para clientes fora de Rust |
| `fixtures` | mensagens de conformidade |
| `docs` | semântica, versionamento e transportes |

## Modelo

Toda mensagem é uma linha JSON UTF-8:

```json
{"type":"request","id":7,"method":"search","params":{"query":"bob dylan","limit":5}}
```

Tipos:

- `hello`: handshake e capabilities;
- `request`: comando com `id` monotônico;
- `response`: resultado ou erro, nunca os dois;
- `event`: notificação do servidor.

## Compatibilidade

- `major` igual é compatível.
- `minor` só adiciona campo opcional, método ou capability.
- Campo desconhecido é ignorado.
- Valor extensível usa código string, não enum fechado.

## Comandos

Na raiz do monorepo:

```bash
cargo fmt --all --check
cargo clippy -p talune-protocol --all-targets -- -D warnings
cargo test -p talune-protocol
cargo test -p talune-protocol --features fake
python protocol/scripts/validate_fixtures.py
```

## Documentação

- [Índice](docs/README.md)
- [Arquitetura](docs/architecture.md)
- [Rota](docs/route.md)
- [Versionamento](docs/versioning.md)
- [AGENTS.md](AGENTS.md)

## Licença

Licenciada sob a Apache License, Version 2.0. Ver [LICENSE](LICENSE).
