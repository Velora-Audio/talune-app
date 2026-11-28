# Item da rail

Linha de navegação da rail expandida e botão da rail colapsada.

## Anatomia

Linha com ícone à esquerda e rótulo; na rail colapsada, só o ícone com
tooltip. Marca no topo vira seta de expandir no hover.

## Tamanhos

| Medida | Valor |
| --- | --- |
| linha | `size.sidebarRow` 40 |
| ícone expandido | 20 |
| ícone colapsado | 24 |
| botão na rail colapsada | 40 |

## Tokens

`size.sidebarRow`, `size.rail`, `size.railCollapsed`, `color.textPrimary`,
`color.textSecondary`, `color.overlaySelected`, `color.overlayHover`,
`color.accent`, `motion.fast`.

## Estados

| Estado | Mudança |
| --- | --- |
| default | ícone e texto `textSecondary` |
| hover | fundo `overlayHover` |
| pressed | fundo `overlayPressed` |
| focus | anel de foco com tooltip visível |
| active | fundo `overlaySelected`, barra de 2 px `accent`, texto `textPrimary` |
| disabled | opacidade `disabled`, sem ação |
| collapsed | só ícone; rótulo em tooltip no hover e no foco |

## Comportamento

- Clique troca o conteúdo sem recarregar a janela.
- Colapso manual persiste entre sessões; abaixo de 1024 colapsa sozinho.
- Item ativo nunca usa ciano como fundo, só a barra lateral de 2 px.
- Upload some da lista quando a aba de uploads está oculta. `WIP`: sem
  backend no cliente.

## Acessibilidade

- Lista de navegação com item atual anunciado.
- Todo botão tem nome acessível, inclusive sem rótulo visível.
- Ordem de foco de cima para baixo; tooltip legível por leitor de tela.
