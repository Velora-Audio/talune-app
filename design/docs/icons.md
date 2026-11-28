# Ícones e controles de ícone

Documento de identidade. Vale para o cliente único Svelte 5 + Tauri 2 nos
cinco alvos: Windows 11, macOS 13+, Android, iOS 16.4+ e Android TV. O
vocabulário, os tamanhos e as regras são os mesmos em todos.

## 1. Conjunto

- **Lucide** (`https://lucide.dev`), licença ISC. É o conjunto canônico do produto.
- Desenho base: `viewBox` 24×24, traço 2, `fill: none`, pontas e junções
  arredondadas.
- O cliente consome SVG com o `viewBox` 24×24; a espessura do traço é a mesma
  em qualquer tamanho.
- Cada ícone é referenciado por nome semântico (`Play`, `Pause`, `Shuffle`),
  nunca por codepoint ou glifo solto.

## 2. Regras de encaixe

1. O controle contém o ícone com folga. Ícone maior que o botão é proibido.
2. Ícone usa o `viewBox` do SVG, para a geometria de 24 caber exatamente no
   tamanho pedido.
3. Espaçamento mínimo interno: 4 unidades entre a borda do controle e o ícone.
4. Um único peso de traço em todo o app. Não engrossar nem afinar por contexto.
5. Cor por token: repouso `textSecondary`, hover e ativo `textPrimary`,
   desabilitado `disabledText`.
6. Nome acessível e tooltip sempre presentes.

## 3. Tamanhos

| Contexto | Botão | Ícone | Uso |
| --- | --- | --- | --- |
| Transporte principal | 40 | 16 a 20 | play/pause sobre disco, anterior e próximo |
| Transporte secundário | 32 | 16 | shuffle e repetir |
| Navegação lateral | 40 | 18 | Home, Explorar, Feed, Upload, Coleção |
| Ação em linha | 32 | 16 | curtir, `...`, fila, dispositivo, volume |
| Link de origem | auto | 12 | linha "tocando de" no player bar |
| Chevron de paginação | 32 | 14 | setas de prateleira |
| Estado vazio | 44 | 44 | ilustração de vazio |

## 4. Botão de play

- Disco circular branco (`textPrimary`), raio = diâmetro ÷ 2. Diâmetro 36 em
  um botão de 40.
- Glifo de play/pause escuro (`background`), 16, centralizado, com folga
  mínima de 10 por lado dentro do disco.
- Forma sempre circular. Não usar raio de canto pequeno: um quadrado
  arredondado com raio menor que metade do lado está errado.
- Desabilitado: disco `surfaceRaised` e glifo `disabledText`.
- O disco é um elemento de fundo, não um ícone.

## 5. Linha de origem da reprodução

- Estrutura: ícone de tipo + nome da origem + link para a página.
- Ícone de tipo: playlist, álbum, artista, busca, mix, rádio ou coleção.
- Exemplo de origem: `Álbum: Desire`, `Busca: Bob Dylan`.
- O ícone é o mesmo do tipo na navegação, em 12.
- A origem é dado de estado de reprodução, não texto fixo da UI.

## 6. Badge de qualidade

- Pill de altura 22 no player bar, padding 8, raio pill.
- Fundo a 10% da cor do tier e borda de 1 px a 50% da cor do tier.
- Texto na cor do tier, no formato canônico do Talune `%d-BIT %sHZ %s`, com
  exemplo `16-BIT 44.1KHZ FLAC`. Sem codec conhecido, usar só `16-BIT 44.1KHZ`.
- Tokens: `color.qualityLossless` `#33FFEE`, `color.qualityHiRes` `#FFD432`,
  `color.qualityMaster` `#FFD432`, `color.qualityLow` `#E4E4E7`.
- O badge usa fundo a 10% e texto ou borda na cor sólida do token.
- Hi-Res usa a cor de MAX, porque é o mesmo tier exibido. Não existe tier
  âmbar.
- O cliente único consome os mesmos tokens em todos os alvos.
- Badge de bit-perfect é separado: fundo `accent` a 10% e texto `accent`,
  com rótulo `BIT-PERFECT`. Sem bit-perfect, o estado usa `textSecondary`
  (`COMPARTILHADO`, `CONVERTIDO`, `PRONTO`).
- Números da barra (tempos e rótulo de qualidade) usam Geist normal, nunca
  Geist Mono.

## 7. Diferenças de desenho

- O Talune usa Lucide em traço, com um conjunto único para transporte e
  navegação.
- Todo ícone usa `viewBox` 24, sem tamanho variável por ícone.
- O badge de qualidade usa fundo chapado a 10% com borda a 50%, sem gradiente
  ou brilho.

## 8. Pendências

- Variantes preenchidas para play/pause/anterior/próximo, se o resultado em
  traço não agradar em tamanho pequeno.
- Blur do player bar: requer avaliação de `backdrop-filter` no WebView e
  mudança na nota de `tokens/platform/*.json`.
- Gradiente e brilho do badge de qualidade.
