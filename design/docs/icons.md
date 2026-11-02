# Ícones e controles de ícone

Documento de identidade. Vale para Windows (WinUI 3), macOS e iOS (SwiftUI),
Android (Compose) e Linux. A forma de desenhar é nativa; o vocabulário, os
tamanhos e as regras são os mesmos.

## 1. Conjunto

- **Lucide** (`https://lucide.dev`), licença ISC. É o conjunto canônico do produto.
- Desenho base: `viewBox` 24×24, traço 2, `fill: none`, pontas e junções
  arredondadas.
- No Windows o traço é convertido em contorno preenchido no gerador
  (`tools/lucide-gen`, kurbo), porque `PathIcon` preenche e não desenha traço.
  A espessura resultante é a mesma do traço 2 em 24.
- Cada ícone é referenciado por nome semântico (`Play`, `Pause`, `Shuffle`),
  nunca por codepoint ou glifo solto.

## 2. Regras de encaixe

1. O controle contém o ícone com folga. Ícone maior que o botão é proibido.
2. Ícone é desenhado por `Viewbox` (Windows) ou escala equivalente, para a
   geometria de 24 caber exatamente no tamanho pedido.
3. Espaçamento mínimo interno: 4 unidades entre a borda do controle e o ícone.
4. Um único peso de traço em todo o app. Não engrossar nem afinar por contexto.
5. Cor por token: repouso `textSecondary`, hover e ativo `textPrimary`,
   desabilitado `disabledText`.
6. `AutomationName` e tooltip sempre presentes.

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
- Texto na cor do tier, no formato oficial `%d-BIT %sHZ %s`, com exemplo
  `16-BIT 44.1KHZ FLAC`. Sem codec conhecido, usar só `16-BIT 44.1KHZ`.
- Tokens: `color.qualityLossless` `#33FFEE`, `color.qualityHiRes` `#FFD432`,
  `color.qualityMaster` `#FFD432`, `color.qualityLow` `#E4E4E7`.
- Valores medidos na spec oficial (`labs/UI-Official/screens/now-playing.md`,
  seção **Qualidade exibida**): MAX fundo `#1AFFD432` texto `#FFD432`; High e
  HiFi fundo `#1A33FFEE` texto `#33FFEE`; Low fundo `#1AFFFFFF` texto
  `#E4E4E7`; Atmos fundo `#1AFFFFFF` com stroke `#E4E4E7`. "MAX in gold and
  HiFi in cyan" (`settings_player_quality_color_description`). No desktop a
  cor vai no texto e no realce; fundo a 10% é o padrão Android.
- Hi-Res usa a cor de MAX, porque é o mesmo tier exibido. Não existe tier
  âmbar.
- O Windows já espelha esses valores no build `develop-48333b4`; Apple e
  Android consomem os mesmos tokens.
- Badge de bit-perfect é separado: fundo `accent` a 10% e texto `accent`,
  com rótulo `BIT-PERFECT`. Sem bit-perfect, o estado usa `textSecondary`
  (`COMPARTILHADO`, `CONVERTIDO`, `PRONTO`).
- Números da barra (tempos e rótulo de qualidade) usam Geist normal, nunca
  Geist Mono.

## 7. Diferenças em relação ao TIDAL oficial

- O TIDAL desenha o transporte com geometria **preenchida** (play, pause,
  anterior, próximo) e o restante em traço. O Talune usa Lucide em traço,
  convertido para preenchimento, para manter um conjunto único.
- O TIDAL usa `viewBox` variável por ícone (16, 20 e 24). O Talune normaliza
  tudo em 24.
- O TIDAL aplica gradiente e brilho no badge de qualidade. O Talune usa fundo
  chapado a 10% com borda a 50%, por enquanto.

## 8. Pendências

- Variantes preenchidas para play/pause/anterior/próximo, se o resultado em
  traço não agradar em tamanho pequeno.
- Blur do player bar: requer avaliação de backdrop na WinUI 3 e mudança na
  nota de `tokens/platform/windows.json`.
- Gradiente e brilho do badge de qualidade.
