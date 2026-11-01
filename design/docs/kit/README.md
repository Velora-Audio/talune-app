# Kit de UI Talune

Fonte de verdade visual do Talune para Windows, macOS, Android e iOS. O kit é
um contrato de design: valores, medidas, estados e comportamento. Ele não
contém código de produto, tela implementada nem asset final.

## Escopo

| Plataforma | Layout | Entrada principal |
| --- | --- | --- |
| Windows | desktop | mouse, teclado |
| macOS | desktop | trackpad, teclado |
| Android | mobile | toque, D-pad em TV fora do kit |
| iOS | mobile | toque |

Desktop cobre uma família de layout com overrides de plataforma. Mobile cobre
outra. As duas compartilham cor, tipografia, espaço, raio, movimento e
componentes; mudam navegação, densidade e tamanho de alvo.

## Conteúdo

| Arquivo | Papel |
| --- | --- |
| `tokens/talune.tokens.json` | token canônico v3 |
| `tokens/platform/*.json` | diferenças por plataforma |
| `foundations.md` | cor, espaço, raio, elevação, opacidade, z-index |
| `typography.md` | 11 estilos de texto e regras |
| `adapt.md` | breakpoints, overrides e o que nunca muda |
| `layout-desktop.md` | shell, rail, top bar, player, fila |
| `layout-mobile.md` | header, conteúdo, mini player, tab bar, sheet |
| `components.md` | regras gerais e índice |
| `components/*.md` | 33 componentes |
| `port-contract.md` | matriz Windows ↔ macOS |
| `reference/tidalfast-blueprint/` | estudo de UI (informa, não normatiza) |
| `patterns.md` | estados, foco, carregamento, movimento |
| `decisions.md` | pendências e divergências registradas |
| `preview/index.html` | galeria gerada do token |

## Como usar

1. Leia `foundations.md` e `adapt.md` antes de desenhar qualquer tela.
2. Consuma token semântico; não invente valor literal.
3. Componente novo entra em `components/` com anatomia, estados e tokens.
4. Mudou token? Rode `python generators/preview/build.py` e atualize a
   galeria no mesmo commit.
5. Nenhum app declara cor, tamanho ou raio literal.

## Tema

Só existe tema escuro. Não há tema claro nem detecção de preferência do
sistema. Cor de destaque do sistema não substitui o acento do produto.

## Limites

- Sem Mica, Acrylic, vibrancy ou azul do sistema como identidade.
- Sem ícones e splash finais.
- Sem fonte proprietária embutida até existir licença de distribuição.
- Medidas observadas do app oficial estão marcadas em `decisions.md`; o resto
  é decisão do Talune.
