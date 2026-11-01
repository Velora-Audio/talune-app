# Layout desktop

Vale para Windows e macOS. Números vêm de `size` no token; medidas do
estudo em `../reference/tidalfast-blueprint/` informam, não normatizam.

## 1. Grade

```text
┌──────────┬─────────────────────────────────────────────┐
│          │ top bar 56                                  │
│ rail 240 ├─────────────────────────────────────────────┤
│          │                                             │
│          │ conteúdo (padding 20, gap 40)               │
│          │                                             │
├──────────┴─────────────────────────────────────────────┤
│ player bar 88                                          │
└────────────────────────────────────────────────────────┘
```

- Janela mínima: 960×640.
- Conteúdo máximo: 1440, centralizado acima disso.
- Fila de 360 entra à direita do conteúdo a partir de 1440; abaixo disso é
  overlay sobre o conteúdo.
- Top bar e player bar não rolam.

## 2. Rail

| Estado | Largura | Conteúdo |
| --- | --- | --- |
| expandido | 240 | marca, navegação, coleção, playlists |
| colapsado | 72 | só ícones e capas, com tooltip |

Ordem de navegação: marca, Música, Explorar, Feed, Upload, Coleção. A
Coleção abre submenu com 9 itens: Mixes e rádio, Playlists, Álbuns,
Faixas, Vídeos, Perfis, Compras, Salvar para depois, Baixados. O submenu
é flyout de 190 por 40 por item ao lado da linha; com a opção de mostrar
a coleção na rail, os 9 itens viram linhas próprias sob o cabeçalho.

Abaixo da navegação, o cabeçalho "Todas as playlists" (54 de altura) com
botões de criar (`+`) e ordenar (24 cada). Cada linha de playlist tem 52
de altura com capa, título e subtítulo; comando de play na capa e menu de
contexto por linha. Pastas agrupam playlists com nome, contagem e estado
colapsado.

- Item de navegação: 40 de altura; item ativo com fundo
  `overlaySelected`, barra de 2 px em `accent` à esquerda e texto
  `textPrimary`.
- Item inativo: texto `textSecondary`; hover `overlayHover`.
- Colapso manual persiste; abaixo de 1024 colapsa automático.
- Rail colapsada usa caixas de 52 para capas de playlist; contexto tocando
  mostra selo de volume sobre a capa.
- Rodapé: configurações, perfil, estado da conexão.

## 3. Top bar

- Altura 56, padding horizontal 20.
- Esquerda: voltar e avançar (histórico próprio da UI).
- Centro: campo de busca com largura máxima de 460.
- Direita: título da tela em `title` só quando não houver busca; ações
  contextuais.
- Fundo `background` com borda inferior `border` quando o conteúdo rolar.

## 4. Home

Coluna limitada a 1500 (1540 com padding), 40 entre blocos.

- Abas do feed: Para você, Seleções dos Editores, Uploads. Estado
  `WIP`: abas de Editores e Uploads sem dado real no port.
- Atalhos em grade de 3 colunas: tile de 60 com arte 44.
- Grade compacta de músicas: linhas de 72 com capa 56, até 3 colunas,
  vão 32, 3 linhas.
- Cartões de destaque editorial em proporção 400/550, vão 16.
- Prateleiras com cabeçalho, setas de paginação e "Ver tudo" que abre a
  página de dados ou o módulo.
- Seções de álbuns com 3 capas por linha, setas e "Ver tudo".

## 5. Explore

- Título 27 com vão 24 até o primeiro módulo.
- Em destaque: promos editoriais como cartões largos.
- Linhas de pills com 46 de altura e vão 20 para gêneros e seleções.
- Grade de links com ícone em 3 colunas, linhas de 58: Gêneros, Humores,
  Décadas, New, Top, Vídeos.
- Tabelas de faixas com 5 linhas antes do "Ver tudo".
- Página de dados com uma grade ou uma tabela e "Carregar mais".
- Estado `WIP`: listas de gêneros, humores e décadas vêm do servidor,
  sem lista fixa no produto.

## 6. Biblioteca

Dez abas: Mixes e rádio, Playlists, Álbuns, Faixas, Vídeos, Perfis,
Compras, Salvar para depois, Baixados, Uploads. Cabeçalho padrão com
título 27, filtro 32 e grade de cartões 232; ordenação salva por página
(data de adição, alfabética, artista, lançamento, modificação).

- Mixes e rádio sem filtro; Faixas com hero, ações e tabela.
- Vídeos em grade 16:9; Salvar para depois com pills por tipo; Compras
  com abas sublinhadas Álbuns e Faixas.
- Baixados com fila, coleções e tabela; Uploads com grade própria e
  pílula "+ Upload".
- Estado `WIP`: Compras, Salvar para depois, Baixados e Uploads sem
  backend no port.

## 7. Player bar

Três zonas: esquerda, centro e direita.

- Esquerda (flexível): capa 52, título `body`, artista `bodySmall`, botão
  de favoritar.
- Centro: transporte (anterior 40, play 40, próximo 40, embaralhar e
  repetir 32) e progresso com tempos.
- Direita: letra, fila, qualidade, volume, dispositivo.
- Altura 88; capa 52; progresso de 4 px de altura, com área de toque de 16.
- Bit-perfect e tier sempre visíveis quando ativos.
- Clique na capa ou no título abre Now Playing.

## 8. Now Playing

Takeover de duas colunas.

- Esquerda: capa de 500 a 620, título `display`, artista `subheading`,
  meta.
- Direita: 3 abas — Letras, Créditos, Fila.
- Letras sincronizadas com linha ativa em destaque e rolagem automática;
  rolagem manual pausa o acompanhamento e mostra botão de voltar.
- Fundo na cor dominante da capa em lightness ~30%, escurecida; nunca
  branco.
- Player bar permanece na base.

## 9. Fila

- Painel flutuante de 334 com raio 12 (estudo); contrato vigente usa
  `size.queuePanel` 360 com cabeçalho de 56 e linhas de 48. Divergência
  registrada em [decisions](decisions.md).
- Página de fila com abas Fila e Recentes; salvar como playlist, limpar,
  inserir, mover e remover.
- Reordenar por arraste; item atual com `accent` e barra de 2 px.
- Ações por linha: tocar agora, remover, mover para o topo.
- Vazia: "Queued tracks appear here." com ação de adicionar.

## 10. Overlays

| Camada | z-index | Comportamento |
| --- | --- | --- |
| menu | 100 | fecha com clique fora e Esc |
| fila overlay | 100 | cobre conteúdo, não a player bar |
| sheet | 200 | usado só em janela estreita |
| dialog | 300 | foco preso, Esc fecha |
| toast | 400 | 4 s, sem foco |

## 11. Foco e teclado

- Ordem: rail, top bar, conteúdo, player bar, overlays.
- Foco visível com anel de `size.focusRing`.
- Atalhos: espaço play/pause, setas seek, Ctrl/Cmd+F busca, Ctrl/Cmd+P
  configurações, F11 tela cheia.
- Foco nunca é perdido ao trocar de faixa.

## 12. Estados

- Vazio: mensagem centralizada com ação única.
- Carregando: skeleton com a mesma grade; sem spinner infinito.
- Erro: cartão de 480, `surfaceRaised`, raio 8, elevação 3, ação de repetir.
- Offline: faixa persistente acima do conteúdo, sem bloquear a biblioteca
  local.
