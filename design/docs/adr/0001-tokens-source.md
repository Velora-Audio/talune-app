# ADR 0001 — Tokens como fonte única

Status: aceito em 2026-10-27. Superado em parte pelo ADR 0001 da raiz: o
cliente é único, Svelte 5 + Tauri 2, e consome os tokens em CSS; os artefatos
XAML, Swift e Kotlin ficam como legado dos clientes arquivados.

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
