# Referência de estudo: blueprint tidalfast

Material de estudo de UI copiado de
`labs/docs/tidalfast-blueprint/` em 2026-11-01: arquivos `01`–`13`,
`TELAS-1/2/3.json` e `blueprint.json`. O `12-talune-mapping.md` é o mapa
| `blueprint.json` | Estudo consolidado por maquina |
de estado Talune × tidalfast; ele é referência de acompanhamento, não
entrada normativa do kit.

## Fonte

`CIoudGuy__tidalfast` (snapshot em `labs/refs/`), leitura técnica do
front com medidas e rótulos presos a `arquivo:linha`. Ver o `README.md`
do diretório de origem para método, licença MIT do código e limites de
uso.

## O que este material é

Estudo de interface de terceiros para informar o kit do Talune. Não é
spec normativa: nada aqui vira comportamento do Talune por existir no
estudo. Toda medida aproveitada precisa de token, componente ou decisão
registrada no kit.

## Regra de precedência

`talune-design` vence o estudo em cor, tipografia e medida. Em caso de
divergência, vale o token canônico (`tokens/talune.tokens.json`), a
paleta e as decisões em `docs/kit/decisions.md`. Divergências conhecidas
entre estudo e contrato ficam em `docs/kit/decisions.md`, não aqui.

## Conteúdo

| Arquivo | Assunto |
| --- | --- |
| `01-shell-navegacao.md` | Janela, sidebar cheia/rail, top bar |
| `02-home-explore.md` | Home, abas do feed, Explore |
| `03-busca.md` | Campo global, dropdown, filtros |
| `04-biblioteca-colecao.md` | Dez abas da coleção, ordenação |
| `05-detalhe.md` | Playlist, álbum, artista, mix, rádio, perfil, vídeo |
| `06-player-fila-nowplaying.md` | Player bar, volume, fila, now playing, letras |
| `07-eq-visualizer-overlay.md` | EQ, visualizador via plugin, fundo |
| `08-menus-dialogs-toasts.md` | Menus, diálogos, toasts, tray |
| `09-settings.md` | 50 registros de settings |
| `10-atalhos-input.md` | Teclado, mouse, drag & drop |
| `11-tokens-componentes.md` | Cores, tipografia, widgets do estudo |
| `12-talune-mapping.md` | Matriz de estado Talune Windows x Swift |
| `13-roadmap.md` | Ordem de implementação do estudo |
| `TELAS-1/2/3.json` | Inventários brutos da extração |
| `blueprint.json` | Estudo consolidado por maquina |

## Limites

Sem código, assets, fontes ou ícones de terceiros neste diretório. Sem
cópia de layout pixel a pixel. Rótulos em inglês do estudo são texto da
UI observada, não strings do produto Talune. Itens marcados `WIP` no
estudo continuam `WIP` aqui: não inventar medida, tela ou setting para
preencher lacuna.
