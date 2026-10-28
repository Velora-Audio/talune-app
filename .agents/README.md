# Skills da raiz

Biblioteca ampla para uso durante qualquer projeto do workspace.

- Fonte canônica: [`.agents/skills`](skills).
- Lock: [`skills-lock.json`](../skills-lock.json).
- Cada repo de produto tem um subconjunto curado e o próprio lock.

## Regra

Skill da raiz orienta processo. Skill do repo orienta a stack e as decisões
daquele repositório. Em conflito, vale o `AGENTS.md` do repo.

Uma skill da raiz pode citar exemplos de outras stacks. Isso é material de
processo, não escolha de produto. Nenhum repo de produto usa runtime web.

## Fora da biblioteca

- Skills de browser e frontend web.
- Skills que recomendam XML/Fragments em Android; o produto usa Compose.
- Skills com conteúdo de indexação semântica; fora do escopo do produto.
