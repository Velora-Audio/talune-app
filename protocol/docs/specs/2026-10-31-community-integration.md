# Integração community — protocolo v1.4

Data: 2026-10-31.

## 1. Escopo

Integração local da branch `feat/protocol-v1.4-community` na `main` de
`talune-protocol`. O contrato sobe para v1.4 sem remover campo, método ou
evento da v1.3. Nenhum código de terceiros foi copiado.

## 2. Decisões

- v1.4 é aditivo: `response.method`, `event.seq` e `status.seq` são opcionais.
- `response.method`, quando presente, ecoa o método da requisição; `id`
  continua sendo a correlação canônica.
- `event.seq` e `status.seq` são monotônicos por conexão. Registro novo em
  `docs/specs/2026-11-04-params-and-seq.md`: evento filtrado pelo servidor
  não avança o contador.
- `volume.set` e `previous` entram no wire. Até o engine implementar, a
  resposta correta continua sendo `unsupported_method`.
- `Quality::Unknown` não sobe teto, não é escolhido automaticamente e não
  reordena a escada conhecida.
- `Buffered` continua sendo o default de playback; a v1.4 não muda essa
  escolha.

## 3. Mudanças

- `Cargo.toml` e `Cargo.lock`: crate `0.2.0`, `PROTOCOL_MINOR = 4`.
- `src/lib.rs`: campos `seq` em eventos e snapshots, `method` em responses,
  métodos `volume.set` e `previous`, tratamento de qualidade desconhecida.
- `src/fake.rs`: `FakeDaemon` com feature `fake`.
- `schema/v1/message.schema.json`: validação por método, com `method` opcional
  em response.
- `fixtures/`: 90 fixtures, incluindo requests/responses dos 27 métodos,
  11 eventos e compatibilidade v1.0 a v1.3.
- `scripts/validate_fixtures.py`: validação recursiva da árvore de fixtures.
- Docs: `docs/status.md`, `docs/route.md`, `CHANGELOG.md` e ADR 0002 da
  branch.

## 4. Conflitos

Nenhum. O merge `--no-ff` da branch na `main` foi automático.

## 5. Testes executados

```sh
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo test --features fake
python3 scripts/validate_fixtures.py
```

Resultado:

- fmt e clippy verdes.
- `cargo test`: 46 testes passando (7 unitários, 35 de contrato, 4 de
  cobertura).
- `cargo test --features fake`: 53 testes passando (46 + 7 de fake).
- `validate_fixtures.py`: `90 fixtures ok`.

## 6. Pendências

- Push da `main` local e tag `v1.4.0`; nada foi publicado.
- Implementar `volume.set`, `previous`, `auth.status`, `settings.get` e
  `settings.set` no engine Windows.
- Adotar `status.seq` no engine; `response.method` e `event.seq` já são
  emitidos pelo daemon Windows.
- Matriz automatizada de conformidade entre core e apps contra `FakeDaemon`.

## 7. Risco e licença

O contrato é proprietário e não carrega código de terceiros. Nenhuma chave,
URL assinada ou token entra em fixture. A decisão sobre DRM continua no core,
não no protocolo: o wire pode transportar metadados, mas nenhum caminho de
licença, CDM ou decifra é criado aqui.
