# Auditoria do protocolo — 2026-10-31

Base: main `79ca95c`. Escopo: riscos de contrato e CI; plano v1.4 coerente.
Tasks 1–7 do plano v1.4 não implementadas nesta rodada; task 8 já está no
Windows.

## 1. Análise (triagem do briefing GLM)

| Achado | Decisão | Mudança |
| --- | --- | --- |
| Enums fechados no wire (`Quality`, `DenialReason`; schema com `enum`) | Required, alta confiança | Rust com variante `Unknown(String)` + `parse` leniente; schema sem `enum`; fixture e testes de valor desconhecido |
| CI valida só `fixtures/*.json` | Required, alta confiança | `scripts/validate_fixtures.py` recursivo + CI chama o script |
| `#[cfg(any(test, feature = "fake"))]` quebra `cargo test` puro | Required, alta confiança | Plano corrigido: `#[cfg(feature = "fake")]` na lib + `#![cfg(feature = "fake")]` no teste de integração |
| Defs do plano sem `required` explícito | Required, alta confiança | Plano tasks 3–4 com `required` só no exigido (`play` exige `tracks`; resto opcional) |
| Falta `volume.set` e `previous`; volume só leitura | Required p/ UI | Documentado como adição v1.4 proposta, engine pendente; sem método inventado nesta rodada |
| `auth.login`/`logout` indefinidos; taxa de `position` sem spec | Required p/ UI | Documentado como lacuna v1.4, engine pendente |
| `playbackState` sem `status` obrigatório no schema | Correção junto ao wire | Schema exige `status`, igual ao Rust |
| Defs `authState`/`quality` mortos; `event.seq` sem semântica de gap | Opcional | `authState` fia nas tasks 3–4; `seq` documentado sem semântica de gap |
| Exemplos hello `minor` 0/1; contagem de testes hardcoded | Opcional | Diferidos (ver §4) |

Nada foi removido; nenhum campo passou a obrigatório no Rust. Versão segue
v1.3; adições v1.4 entram pelo plano.

## 2. Mudanças

- `test(protocol): validate fixtures recursively` — `scripts/validate_fixtures.py`,
  CI recursivo (`python`, compatível com Ubuntu e Windows).
- `fix(protocol): accept unknown quality and denial codes` — `src/lib.rs`,
  schema, fixture `event-playback-denied-unknown.json`, 2 testes, nota em
  `docs/methods.md`.
- `docs(protocol): audit 2026-10-31` — este arquivo, plano corrigido,
  `status.md`, `route.md`, `CHANGELOG.md`.

Detalhe do wire aberto: `Quality`/`DenialReason` serializam como string e
desserializam qualquer string (`From<String>` via `parse`, resto cai em
`Unknown`). `as_str` passou de `const fn(self) -> &'static str` para
`fn(&self) -> &str`; `Copy` removido (variante com `String`). Chamadas
`X.as_str()` e `parse` existentes continuam compilando.

## 3. Testes

- `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test`: verdes (4 unit + 22 integração).
- `python3 scripts/validate_fixtures.py`: 15 fixtures ok, incluindo
  `reason` desconhecido (prova ponta a ponta de que o schema não fecha valores).
- `cargo test` puro continua verde: nenhum módulo `fake` existe ainda, então
  nada quebrou; o gate corrigido vale para a task 6 futura.

## 4. Pendências

1. Tasks 1–7 do plano v1.4 (`response.method`, `event.seq`, fixtures por
   método/evento, `FakeDaemon`, release 1.4).
2. `volume.set` e `previous` como métodos v1.4 aditivos, com fixtures e
   `required` explícito; engine responde `unsupported_method` até implementar.
3. Spec de `auth.login`/`logout` (ou decisão de ficar só em `auth.status`) e da
   taxa/gatilho de `position`.
4. Fiar `authState`/`tier` na validação por método (tasks 3–4).
5. Fixtures de compat com hello `minor` 0/1; remover número hardcoded de testes
   da task 7.
