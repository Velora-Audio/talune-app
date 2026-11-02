# Decisões abertas

## 1. Cor de Hi-Res

Decisão fechada em 2026-11-02: `qualityHiRes` usa `#FFD432`, a mesma cor de
`qualityMaster`. A spec oficial (`labs/UI-Official/screens/now-playing.md`,
seção **Qualidade exibida**) mostra MAX em dourado e HiFi em ciano, sem tier
âmbar. Hi-Res e MAX são o mesmo tier exibido, então não há cor própria.

- Estado: aplicado no token; `#F59E0B` não está em uso.
- Impacto: o badge Hi-Res deixa de parecer um tier que o produto não tem.
- Par de uso: fundo `#1AFFD432` (ARGB medido) e texto ou borda `#FFD432`.
- Espelho: Windows no build `develop-48333b4`; Apple e Android consomem os
  mesmos tokens.

## 2. Line height do corpo

`lineHeightBody` é 1.4. O app oficial usa 1.5 no corpo (16/24).

- Estado: token legado mantido; os estilos nomeados usam px explícitos
  (16/24 = 1.5).
- Impacto: quem consumir o token antigo obtém 22,4 em vez de 24.
- Próximo passo: marcar o token como legado e migrar os apps para
  `type.styles`. Remoção só depois da migração.

## 3. Fonte

Decisão fechada em 2026-10-31:

- Fonte de texto: **Geist** (corpo, labels, UI, título).
- Fonte mono: **Geist Mono** (tempo, contadores, bit depth, taxa).
- Nenhuma outra família entra como fallback.
- Licença: SIL OFL 1.1 nas duas; embedding e redistribuição permitidos com
  aviso.
- Cobertura: latin, latin-ext, vietnamita, cirílico e cirílico estendido;
  sem grego. Português coberto.
- Eixos: variáveis de 100 a 900, normal e itálico, nas duas famílias.
- Fonte de display: não existe corte dedicado; `title` e `display` usam
  Geist 700 com tracking -0.02.
- Origem e licença: `assets/fonts/README.md`. Binários entram em
  `assets/fonts/` com o `OFL.txt` de cada família quando os geradores
  XAML, Swift, Compose e Reactor forem rodados.

## 4. Tema claro

Não existe tema claro. O app oficial só tem overrides escuros de biblioteca.

- Estado: o kit é escuro por decisão, não por falta de tempo.
- Impacto: `prefers-color-scheme` não muda a UI.
- Próximo passo: se tema claro entrar, ele precisa de paleta e contraste
  próprios, não inversão automática.

## 5. Proveniência das medidas

Medidas do app oficial vêm de observação de artefatos locais (bundle web,
capturas desktop e APK). Material proprietário.

- Uso permitido: observação e reimplementação independente.
- Proibido: copiar CSS, assets, fontes ou layout pixel a pixel.
- Lacuna: CSS do web não foi capturado; grade, z-index, sombra e easing do
  web não estão medidos. Onde o kit precisa desses valores, ele decide, não
  copia.

## 6. Plataformas sem medida direta

Android tem capturas e strings; iOS não tem artefato no acervo. Medidas de
iOS usam convenção da plataforma (44 pt, safe area, tab bar 49), não
observação.

- Impacto: números de iOS são proposta, não medida.
- Próximo passo: capturar o app iOS antes de tratar esses valores como
  contrato.

## 7. Escopo TV

Android TV fica fora deste kit. Foco ampliado, D-pad e densidade de TV
exigem spec própria.

## 8. Densidade compacta

O kit define uma densidade confortável. Uma densidade compacta para desktop
(linha 40, controle 28) não está definida e não deve ser improvisada por
tela.

## 9. Estudo tidalfast vs contrato

O estudo em `docs/reference/tidalfast-blueprint/` informa, não normatiza.
O kit vence em cor, tipografia e medida. Divergências registradas:

- Fila flutuante: estudo 334/r12; contrato `size.queuePanel` 360. Token
  mantido até decisão de produto.
- Player bar do estudo: shuffle e repeat 32, anterior/play/próximo 40,
  seek clamp 120–704. Adotado em `player-bar.md` via `size.playerAction`.
- EQ do estudo: gráfico ±12 dB, paramétrico ±24 dB, 26+6 presets.
  Contrato mantém subconjunto próprio; resto é `WIP`.
- Sem visualizador nativo no estudo (via plugin). Contrato desenha o
  próprio; `WIP` sem implementação.
- Fonte do estudo não entra: Talune usa Geist e Geist Mono em todo lugar.
- Rótulos em inglês do estudo são texto observado, não strings do produto.
