# ADR 0001 — Tokens como fonte única

Status: aceito em 2026-10-27.

## Contexto

Windows, Apple e Android usam linguagens e toolkits diferentes. Sem uma fonte
única, a paleta e a tipografia divergem.

## Decisão

1. `talune-design` é a fonte única.
2. Token canônico em JSON.
3. Cada app gera seu artefato.
4. App não declara valor literal.
5. Mudança de token exige regenerar os três alvos.

## Consequências

Positivas:

- Identidade consistente.
- Mudança de paleta em um lugar.
- Revisão de acessibilidade central.

Negativas:

- Pipeline de geração por plataforma.
- PR coordenado nos apps.
- Token removido quebra build.

## Alternativas descartadas

- Tokens em cada app: divergência.
- Biblioteca de componentes cross-platform: contraria UI nativa.
