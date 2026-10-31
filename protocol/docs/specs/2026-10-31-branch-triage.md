# Triagem de branches — 2026-10-31

Gestor de branch: GLM. Base da avaliação: `main` `79ca95c`, remoto limpo.

## Branches avaliadas

| Branch | Base | Commits | Decisão |
| --- | --- | --- | --- |
| `audit/2026-10-31-protocol` (`5ca0386`) | `79ca95c` (filha direta) | 3 | Merge FF em `main`, como auditoria/hardening |

Nenhuma branch rejeitada. Backup pré-merge em
`/private/var/folders/9c/nvxsw1ns4s1d_rmmf2_b19f40000gn/T/opencode/talune-audit-backup-20261031`.

## Commits mergeados

- `60f2969` `test(protocol): validate fixtures recursively`
- `b14956a` `fix(protocol): accept unknown quality and denial codes`
- `5ca0386` `docs(protocol): audit 2026-10-31 and fix v1.4 plan gates`

## Testes executados antes do merge

- `cargo fmt --all --check`: verde.
- `cargo clippy --all-targets -- -D warnings`: verde.
- `cargo test`: 26 passed (4 unit + 22 integração), 0 failed.
- `python3 scripts/validate_fixtures.py`: 15 fixtures ok.

## Limite declarado

Merge é hardening de contrato e CI. v1.3 NÃO está pronto para freeze de UI.
Nada abaixo foi resolvido por esta branch.

## P0/P1 remanescentes

1. Tasks 1–7 do plano v1.4: request/result schemas por método, fixtures por
   método/evento, `response.method`, `event.seq`, `FakeDaemon`, matriz de
   compatibilidade.
2. `volume.set` e `previous` não existem; volume é só leitura no snapshot.
3. `auth.login`/`auth.logout` sem spec (`auth.status` é só leitura).
4. Taxa e gatilho do evento `position` sem spec.
5. Fiar `authState`/`tier` na validação por método (tasks 3–4).
6. Fixtures de compat com hello `minor` 0/1; contagem de testes hardcoded na
   task 7.
