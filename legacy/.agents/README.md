# Skills da raiz

Biblioteca única de skills do monorepo.

- Fonte canônica: [`.agents/skills`](skills).
- Lock: [`skills-lock.json`](../skills-lock.json).
- 55 packs; o lock tem exatamente as mesmas entradas.
- Cada área tem `AGENTS.md`, mas não mantém cópia de skills nem lock próprio.

## Regra

Skill da raiz orienta processo e stack. Em conflito, vale o `AGENTS.md` da
área e o ADR aplicável. Uma skill pode citar exemplos de outras stacks; isso é
material de processo, não escolha de produto.

O cliente usa o WebView do sistema via Tauri 2, sem Chromium embutido e sem
Node no runtime.

## Fora da biblioteca

- Skills que exigem Chromium embutido, SSR ou Node no runtime.
- Skills que exigem UI nativa por plataforma no cliente; a UI é Svelte 5 sobre
  Tauri 2.
- Skills com conteúdo de indexação semântica; fora do escopo do produto.
