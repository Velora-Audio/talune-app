# Estados, herói e trilhos

Data: 2026-11-09.

## Contexto

Home, Detalhe, Busca e Coleção repetiam markup de esqueleto, erro e carregando.
O herói da Home abria o detalhe nos dois botões, sem tocar. O trilho da Home
paginava a grade no cabeçalho em vez de rolar na horizontal.

## Decisão

### Estados reutilizáveis

- `Esqueleto.svelte` concentra o carregamento com quatro variantes: `trilhos`,
  `detalhe`, `lista` e `grade`. Cada tela escolhe a variante e o rótulo da
  região viva. O brilho só anima em `prefers-reduced-motion: no-preference`.
- `Falha.svelte` concentra o erro: `role="alert"`, `Vazio` com tom de erro,
  mensagem real do core e "Tentar de novo" quando existe ação.
- `Vazio.svelte` continua sendo o estado vazio, sem ação simulada.
- A mensagem vem do contrato. `src/lib/ipc/falha.ts` lê `message`, `code` e
  `retryable` do erro do shell. O estado offline só aparece com o código
  `engine_unavailable`; não há status inventado na UI.

As quatro telas usam os mesmos componentes:

| Tela | Carregando | Erro | Vazio |
| --- | --- | --- | --- |
| Home | `Esqueleto` `trilhos` | `Falha` | `Vazio` |
| Detalhe | `Esqueleto` `detalhe` | `Falha` | `Vazio` |
| Busca | `Esqueleto` `lista` | `Falha` | `Vazio` |
| Coleção | `Esqueleto` `lista` ou `grade` | `Falha` | `Vazio` |

### Herói Continuar

- O destaque é o primeiro item da primeira seção visível com itens, vindo de
  `catalog_home`. Sem item, o herói não existe.
- O herói segue o recorte atual: só aparece com sessão e audiência `user`.
- "Continuar" envia a intenção de play pelo caminho já existente
  (`queue_track` + `play` ou a lista do álbum/artista/playlist). "Ver detalhe"
  navega para a página do item. Nada de posição inventada: o contrato da home
  não traz progresso, então a barra de progresso não aparece.
- Nenhum título de feed no topo do painel.

### Trilho horizontal

- O trilho usa rolagem nativa (`overflow-inline: auto`), sem transformar a
  grade em slider.
- A roda e o trackpad não são interceptados: roda vertical rola a página e o
  gesto horizontal do trackpad usa a rolagem nativa do overflow. O trilho não
  prende a rolagem vertical.
- Os botões anterior e próximo ficam acima do trilho, à direita do título da
  seção, dentro do grupo `Segmentado` das abas da Home. Cada seta é o
  `SetaNavegacao.svelte`, o mesmo componente (ícone, tamanho e estilo) das setas
  de voltar e avançar da barra de navegação (`BotaoHistorico`). As abas For
  you, Editorial e Uploads continuam em `BotaoSegmentado.svelte`.
- Os botões têm `aria-label` por trilho ("Anterior: <seção>" e
  "Próximo: <seção>"), `aria-controls` para a lista, `:focus-visible` e estado
  desabilitado nos extremos.
- A lista recebe foco de teclado e a rolagem por seta do teclado funciona
  nativamente. O clique nos botões pagina uma largura visível.
- A rolagem suave é só CSS, dentro de `prefers-reduced-motion: no-preference`;
  sem a preferência, o clique salta para a página.
- As funções puras de rolagem (`rolagemMaxima`, `limitarRolagem`,
  `destinoDaPagina`, `podeRolar`) ficam no `script module` do componente e têm
  teste próprio.

## Consequências

- Uma mudança de estado visual é feita em um lugar só.
- O controle segmentado da Home e os botões do trilho compartilham o mesmo
  componente, então borda, fundo, foco e hover não divergem.
- O estado offline depende do código real do contrato. Erro comum continua
  erro comum.
- O trilho continua com os cartões e o play no hover; só muda o mecanismo de
  navegação.
- `GradePaginada` segue como grade paginada de seções; não é trilho.

## Fora de escopo

- Progresso de reprodução no herói: a home não devolve posição.
- Rolagem horizontal em `GradePaginada`: a seção é grade, não trilho.
- Estado offline global no shell: cada tela reage ao erro que recebeu.
