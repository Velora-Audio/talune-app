# Overlay

Camadas sobre a página: fundo do now playing, vidro da player bar e
modo compacto. Sem janela overlay dedicada no estudo; "overlay" aqui são
camadas de tinta, desfoque e scrim.

## Anatomia

Fundo do now playing (Blur ou Color) com scrim; player bar transparente
sobre o takeover, podendo flutuar; fila flutuante como cartão; modo
compacto como janela própria always-on-top.

## Tamanhos

| Medida | Valor |
| --- | --- |
| desfoque | blur 28 px, saturate 1.3 |
| crossfade de fundo | 1.2 s |
| fila flutuante | 334, raio 12 |
| compacto | 320 por 320, mínimo 200 por 200 |
| chrome do compacto | círculos de 32 a 12 da borda, glifo 16 |

## Tokens

`color.background`, `color.nowPlayingTint`, `color.scrim`,
`radius.lg`, `elevation.3`, `motion.backdrop`.

## Estados

| Estado | Mudança |
| --- | --- |
| Blur | capa desfocada como fundo com scrim por cima |
| Color | cor chapada da capa com scrim |
| compacto | capa preenche tudo; chrome some sob o ponteiro |
| reduced motion | sem drift nem rotação; transições viram corte |

## Comportamento

- Alternância Blur/Color em Configurações, com previews lado a lado e
  anel na escolha.
- Scrim em duas camadas sobre o fundo para legibilidade; nunca branco.
- Compacto lembra posição e tamanho; arrasta pelos 30 px do topo e capa.
- Fila flutuante ancora na borda direita entre top bar e player bar, com
  fade e deslize de 40 px.
- `WIP`: fundo do player e modo compacto sem implementação no port.

## Acessibilidade

- Fundo decorativo oculto de leitor de tela.
- Contraste de texto sobre capa garantido pelo scrim.
- Compacto mantém nomes e estados de transporte; Escape sai da tela cheia.
