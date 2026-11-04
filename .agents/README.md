# Skills da raiz

Biblioteca ampla para uso durante qualquer projeto do workspace.

- Fonte canônica: [`.agents/skills`](skills).
- Lock: [`skills-lock.json`](../skills-lock.json).
- Cada repo de produto tem um subconjunto curado e o próprio lock.

## Regra

Skill da raiz orienta processo. Skill do repo orienta a stack e as decisões
daquele repositório. Em conflito, vale o `AGENTS.md` do repo.

Uma skill da raiz pode citar exemplos de outras stacks. Isso é material de
processo, não escolha de produto. O cliente usa o WebView do sistema via Tauri
2, sem Chromium embutido e sem Node no runtime.

## Fora da biblioteca

- Skills que exigem Chromium embutido, SSR ou Node no runtime.
- Skills que exigem UI nativa por plataforma no cliente; a UI é Svelte 5 sobre
  Tauri 2.
- Skills com conteúdo de indexação semântica; fora do escopo do produto.
