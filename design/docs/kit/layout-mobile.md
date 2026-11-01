# Layout mobile

Vale para Android e iOS. Números vêm de `size` no token e do override da
plataforma.

## 1. Grade

```text
┌─────────────────────────────┐
│ status bar (safe area)      │
├─────────────────────────────┤
│ header 56                   │
├─────────────────────────────┤
│                             │
│ conteúdo (padding 16)       │
│                             │
├─────────────────────────────┤
│ mini player 64              │
├─────────────────────────────┤
│ tab bar 56 / 49 + safe      │
└─────────────────────────────┘
```

- Largura mínima: 360 Android, 375 iOS.
- Conteúdo em uma coluna; paisagem usa duas colunas em listas.
- Header e tab bar não rolam. Mini player aparece só com faixa carregada.

## 2. Header

- Altura 56.
- Esquerda: voltar, quando houver pilha.
- Centro: título `heading`, truncado com elipse.
- Direita: no máximo duas ações.
- Busca é campo dedicado na tela de busca, não dentro do header.

## 3. Tab bar

Máximo cinco itens: Início, Busca, Biblioteca, Favoritos, Perfil.

- Altura 56 Android, 49 + safe area iOS.
- Ícone de 24 e label `label`.
- Ativo em `textPrimary` com indicador de 2 px; inativo em `textSecondary`.
- Não usa ciano como fundo.

## 4. Mini player

- Altura 64, largura total, acima da tab bar.
- Capa 48, título `bodySmall`, artista `caption`, play/pause e próximo.
- Barra de progresso de 2 px na base.
- Toque abre o player completo; arraste para cima também.

## 5. Player completo

Sheet de tela cheia, com animação `base`.

- Capa quadrada de no máximo 70% da largura, centralizada.
- Título `title`, artista `subheading`, meta `caption`.
- Progresso com tempos em `numeric`.
- Transporte com alvos de 48.
- Ações: favoritar, fila, letra, qualidade, dispositivo.
- Fundo derivado da capa, escurecido; nunca branco.
- Fechar por arraste para baixo ou botão.

## 6. Fila

- Sheet de tela cheia ou metade, conforme largura.
- Linha de 64 com capa 48.
- Arraste para reordenar; swipe para remover com confirmação por toast.

## 7. Safe area

- Respeite topo e base do sistema.
- Tab bar soma o inset inferior; mini player sobe junto.
- Teclado: campo de busca sobe e a lista encolhe; nunca cobre o campo.

## 8. Foco e entrada

- Toque não desenha hover.
- Foco visível com anel de `size.focusRing` só para teclado externo e
  controle.
- Alvo mínimo 44 pt/48 dp, com espaçamento de 8 entre alvos.
- Nenhum gesto é obrigatório: toda ação tem botão alternativo.

## 9. Estados

- Vazio: ícone, título `heading`, corpo `bodySmall`, uma ação.
- Carregando: skeleton de linha 64 e card.
- Erro: texto curto e botão Repetir; sem código técnico na tela.
- Offline: banner de 40 abaixo do header, dispensável.
