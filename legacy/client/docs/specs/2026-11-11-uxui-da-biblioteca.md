# Spec — UX/UI da biblioteca: de listagem para superfície de escuta

Data: 2026-11-11. Repo: `talune-client`. Wire: 1.24. Depende de
`collection-manage` e `recents-play`.

## 1. Princípio

A Coleção responde "o que eu tenho" e "o que eu quero ouvir agora". Hoje ela
responde só a primeira. Toda tela de coleção deve ter uma ação de escuta
óbvia, uma secundária e o resto no menu — nessa ordem de importância.

Três regras de desenho:

1. **Um alvo, uma ação primária.** Cartão e linha têm `Reproduzir` como ação
   primária; `Embaralhar` é secundária; o resto vai para `⋯`.
2. **Nada depende de hover.** Hover antecipa o que o teclado e o toque também
   alcançam.
3. **O core manda.** Ordem, total e estado vêm do core. A UI não calcula
   ordem, não inventa contagem e não promete o que o contrato não devolve.

## 2. Hierarquia por superfície

| Superfície | Ação primária | Secundária | Menu |
| --- | --- | --- | --- |
| Hub da Coleção | abrir item | — | — |
| Hub › Músicas (carrossel) | tocar | — | — |
| Adições recentes › cartão | tocar | embaralhar | abrir, ir ao artista |
| Detalhe de álbum | tocar | embaralhar | salvar/remover, ir ao artista |
| Lista de Músicas › linha | tocar | coração | tocar a seguir, ir ao álbum, ir ao artista, remover |
| Grade de Álbuns/Artistas/Playlists › cartão | tocar | — | abrir, remover, ir ao artista |
| Cabeçalho de Músicas/Favoritos | Reproduzir | Aleatório | ordenar, buscar |
| Cabeçalho de Álbuns/Artistas/Playlists | Aleatório (escopo escolhe o item) | — | ordenar, buscar |

Regra de ouro: o botão só aparece onde o contrato sabe montar a base. Em
Músicas e Favoritos a base é a lista de faixas. Em Álbuns, Artistas e
Playlists a base é a listagem de itens, então o único botão de fila é
`Aleatório`, que pede ao core escolher um item e embaralhar o conteúdo dele.
Nunca `Reproduzir` nesses três: não existe "primeiro álbum" que faça sentido.

## 3. Cartão

```
┌────────────────────┐
│                    │  capa 1:1, raio md
│       capa         │
│                    │
│  ▶  ⤨              │  ações flutuantes no canto inferior direito
└────────────────────┘
  Título do álbum       2 linhas, reticências
  Artista               1 linha, secundário
  [Salvo] · há 3 dias   selo + data relativa
```

- Botões de 36 px no desktop (44 px no toque), fundo `--tl-color-surface`
  com 92% de opacidade, sombra curta, ícone `play` e `shuffle`.
- Ações ficam visíveis no foco e no hover; em `pointer: coarse` ficam sempre
  visíveis.
- O cartão inteiro é alvo de clique para abrir; as ações têm
  `stopPropagation`.
- Foco visível em cada ação com `--tl-size-focus-ring`.
- Selo `Salvo` usa borda e superfície; `N faixas curtidas` usa `accent`.

## 4. Linha de faixa

- Número, título, artista, álbum (quando houver), duração, coração, `⋯`.
- Coração é o único controle que aparece sempre; `⋯` aparece no hover/foco e
  no toque.
- Linha selecionada usa `--tl-color-overlay-hover` e mantém o contraste do
  texto; faixa tocando mantém o indicador atual.
- Duplo clique toca; `Enter` no título toca; `Space` com foco na linha
  alterna reprodução (sem rolar a página).

## 5. Adições recentes

- Cabeçalho: título, contagem de itens carregados, menu de ordenação.
- Chips de filtro (Tudo / Álbuns salvos / Faixas curtidas) na mesma linha do
  menu, alinhados à esquerda.
- Agrupamento por período com `h2` discreto ("Hoje", "Ontem", "Últimos 7
  dias", "Este mês", "Anterior") e respiro `--tl-space-lg` entre grupos.
- Cartões com ações do §3. Álbum salvo mostra `Salvo`; álbum só de curtidas
  mostra `N faixas curtidas` em `accent`.
- A data relativa usa `time datetime` absoluto; "há 3 dias" é rótulo, não
  dado.

## 6. Seleção múltipla

- Modo ligado: caixas de seleção à esquerda de cada linha/cartão, cabeçalho
  ganha "Selecionar tudo nesta página" e "Cancelar".
- Barra inferior fixa: fundo `--tl-color-surface`, borda superior hairline,
  contagem em `aria-live`, ações à direita.
- Contagem muda de cor e de texto quando há mais páginas: "10 nesta página".
- A barra não cobre o player: `bottom` calculado pela altura do player e
  `padding-block-end` da rota.

## 7. Estados

| Estado | Desenho | Copy |
| --- | --- | --- |
| Carregando | esqueleto com a mesma densidade | — |
| Vazio de coleção | `Vazio` com glifo do tipo | "Sua coleção está vazia." + link Explorar |
| Vazio de filtro | `Vazio` menor | "Nada em Baixados." + "Limpar filtro" |
| Erro | `Falha` com "Tentar de novo" | mensagem do core, sem inventar |
| Offline | `Falha` com aviso de conexão | "Sem conexão com o engine." |
| Sincronizando | faixa de status com Cancelar | "Sincronizando sua coleção…" |
| Remoção em massa | diálogo | "Remover N itens da coleção?" |
| Desfazer | faixa flutuante 8 s | "Removidos N itens." + "Desfazer" |

Nenhum estado vazio termina sem saída: sempre uma ação (limpar filtro, tentar
de novo, explorar).

## 8. Cor, tipografia e densidade

- Tokens existentes (`--tl-color-*`, `--tl-space-*`, `--tl-type-*`); nenhum
  valor cru.
- Cor de destaque só em: ação primária, selo de curtidas, item ativo e foco.
  Vermelho só em destruição.
- Densidade: Álbuns e Playlists em grade; Artistas em grade circular; Músicas
  em lista. Alternância grade/lista só para Álbuns, persistida em
  `settings` local; Músicas não tem alternância.
- Título de grupo em `h2`; título de rota em `h1` (visível ou oculto, como
  hoje).

## 9. Movimento

- Ações aparecem com `opacity` e `translateY(4px)` em 140 ms.
- Nada de animação em lista longa; seleção troca de cor sem transição.
- `prefers-reduced-motion`: sem `translate`, só opacidade.

## 10. Acessibilidade

- Toda ação tem nome acessível com o objeto: "Tocar Álbum X", "Embaralhar
  Álbum X".
- Menu `⋯` com `aria-haspopup="menu"`, `aria-expanded` e retorno de foco.
- Barra de seleção em `aria-live="polite"`; diálogo de confirmação com foco
  preso e `Esc`.
- Alvos de 36 px no desktop e 44 px no toque; nunca só ícone sem rótulo.
- Contraste mínimo 4,5:1 para texto e 3:1 para ícones.
- Ordem de tabulação: cabeçalho → filtros → conteúdo → barra de seleção.

## 11. Copy

Português, verbo no infinitivo para ação, sem jargão:

- `Reproduzir`, `Aleatório`, `Tocar a seguir`, `Selecionar`, `Cancelar`.
- `Salvo`, `Salvar`, `Remover da coleção`, `Deixar de seguir`.
- `Adicionado há 3 dias`, `10 nesta página`, `Removidos 10 itens.`

`Aleatório` nunca aparece sozinho em contexto ambíguo: no cabeçalho de grupo
é "Aleatório"; no cartão, "Embaralhar" com o nome do item no `aria-label`.

## 12. Aceite

- Nenhuma ação essencial depende de hover.
- Toda tela de coleção tem ação de escuta alcançável em um `Tab` a partir do
  primeiro item.
- Nenhum número exibido vem de contagem local sem base no core.
- Nenhum estado vazio sem saída.
- Navegação completa por teclado em Recentes, grade e lista.
- Nenhum token cru, nenhum `px` fora dos tokens.
- `prefers-reduced-motion` respeitado.

## 13. Fora desta fatia

- Tema claro.
- Densidade compacta para Músicas.
- Personalização de ordem por arrastar.
- Hub com hero editorial.
