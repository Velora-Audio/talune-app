# Decisões abertas

## 1. Cor de Hi-Res

Decisão fechada em 2026-11-02: `qualityHiRes` usa `#FFD432`, a mesma cor de
`qualityMaster`. Hi-Res e MAX são o mesmo tier exibido, então não há cor
própria.

- Estado: aplicado no token; `#F59E0B` não está em uso.
- Impacto: o badge Hi-Res deixa de parecer um tier que o produto não tem.
- Par de uso: fundo `#FFD4321A` no token e texto ou borda `#FFD432`.
- Consumo: o cliente único usa o mesmo par em todos os alvos.

## 2. Line height do corpo

`lineHeightBody` é 1.4. O corpo usa 1.5 (16/24).

- Estado: token legado mantido; os estilos nomeados usam px explícitos
  (16/24 = 1.5).
- Impacto: quem consumir o token antigo obtém 22,4 em vez de 24.
- Próximo passo: marcar o token como legado e migrar o cliente para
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
  `assets/fonts/` com o `OFL.txt` de cada família quando a exportação CSS do
  cliente for rodada.

## 4. Tema claro

Não existe tema claro. O produto tem tema escuro por decisão.

- Estado: o kit é escuro por decisão, não por falta de tempo.
- Impacto: `prefers-color-scheme` não muda a UI.
- Próximo passo: se tema claro entrar, ele precisa de paleta e contraste
  próprios, não inversão automática.

## 5. Proveniência das medidas

Medidas de layout partem do token `size` e do kit. Quando um valor não existe
no token, a decisão é do Talune e entra aqui.

- Permitido: decidir o valor e documentar a origem da decisão.
- Proibido: copiar CSS, assets, fontes ou layout pixel a pixel de produto de
  terceiro.
- Lacuna: valores sem decisão registrada não entram em componente; o kit
  decide antes de medir.

## 6. Convenções por plataforma

iOS usa convenções da plataforma (44 pt de alvo, safe area, tab bar 49);
Android usa 48 dp. Esses números são proposta de design, não medida de
produto de terceiro.

- Impacto: números de iOS são proposta até validação no cliente.
- Próximo passo: validar esses valores no cliente antes de tratá-los como
  contrato.

## 7. Escopo TV

Android TV entra no kit como layout de 10 pés. Foco ampliado, D-pad e
densidade de TV exigem spec própria; até a spec, os valores de TV são `WIP` e
não se improvisam por tela.

## 8. Densidade compacta

O kit define uma densidade confortável. Uma densidade compacta para desktop
(linha 40, controle 28) não está definida e não deve ser improvisada por
tela.

## 9. Divergências de contrato

O design do Talune é fonte própria. O kit vence em cor, tipografia e
medida. Divergências registradas:

- Fila flutuante: candidato 334/r12; contrato `size.queuePanel` 350,
  paridade com o TIDAL (`--playQueueWidth`) e o TidalFast
  (`QUEUE_WRAPPER_WIDTH`), decidido em 2026-11-07.
- Player bar: shuffle e repeat 32, anterior/play/próximo 40, seek clamp
  120–704. Adotado em `player-bar.md` via `size.playerAction`.
- EQ: gráfico ±12 dB, paramétrico ±24 dB, 26+6 presets. Contrato mantém
  subconjunto próprio; resto é `WIP`.
- Sem visualizador nativo; o contrato desenha o próprio, `WIP` sem
  implementação.
- Fonte: Talune usa Geist e Geist Mono em todo lugar.
- Rótulos em inglês não são strings do produto.
