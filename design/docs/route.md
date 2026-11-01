# Rota de Design

Atualizado em 2026-11-01.

## 1. Fase

Tokens v0.3 com grupo `size` de 31 medidas, overrides por plataforma e
validador. Kit de design com 33 componentes, layout desktop, patterns e
contrato de port Windows/macOS com telas novas (Explore, biblioteca de
10 abas, now playing de 3 abas) e estados `WIP`. Referência de estudo em
`docs/reference/tidalfast-blueprint/`; design vence refs, fonte única
Geist/Geist Mono. UI existe em branches, não na linha principal.

## 2. Próximos passos

1. Fechar contraste de `textMuted` sobre `surface` (4.08, abaixo de 4.5).
2. Gerar `Tokens.xaml`, `Tokens.swift` e `Tokens.kt` no CI.
3. Implementar componentes base nos apps.
4. Fonte display: Geist 700, com licença de distribuição fechada.
5. Fechar ícones e splash.
6. Decidir hero da Home, Touch Bar e bandeja no macOS.

## 3. Critério para a primeira UI

- Nenhum app declara cor literal.
- Tokens gerados para as três plataformas.
- Componentes base com foco, hover, pressed e disabled.
- Contraste e reduced motion validados.
