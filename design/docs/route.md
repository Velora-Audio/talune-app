# Rota de Design

Atualizado em 2026-11-04.

## 1. Fase

Tokens v3 com grupo `size` de 31 medidas, overrides por plataforma e
validador. Kit de design com 33 componentes, layout desktop, patterns e
especificação de telas (Explore, biblioteca de 10 abas, now playing de
3 abas) e estados `WIP`. O design do Talune é fonte própria; fonte única
Geist/Geist Mono. A UI do cliente Svelte 5 + Tauri 2 existe em branches,
não na linha principal.

## 2. Próximos passos

1. Fechar contraste de `textMuted` sobre `surface` (4.08, abaixo de 4.5).
2. Exportar os tokens em CSS para o cliente no CI.
3. Implementar componentes base no cliente Svelte.
4. Fonte display: Geist 700, com licença de distribuição fechada.
5. Fechar ícones e splash.
6. Decidir hero da Home e bandeja no macOS.

## 3. Critério para a primeira UI

- O cliente não declara cor literal.
- Tokens CSS gerados para o cliente único.
- Componentes base com foco, hover, pressed e disabled.
- Contraste e reduced motion validados.
