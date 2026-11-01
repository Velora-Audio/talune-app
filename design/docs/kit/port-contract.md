# Port contract

Matriz de telas e estados do port de UI. Windows (WinUI 3 via
`windows-reactor`) é canônico; macOS (SwiftUI) segue o mesmo mapa com
as diferenças listadas. Nenhuma tela aqui copia layout de terceiros;
medidas vêm do material de estudo registrado no kit.

Legenda de estado por tela: `pronto` (especificado), `parcial`
(falta medida ou comportamento), `decisão` (escolha do Talune).

## Shell

| Aspecto | Windows (canônico) | macOS |
| --- | --- | --- |
| Janela | WinUI 3, título nativo, mínima 960 × 640 | SwiftUI, título nativo, mesma mínima |
| Rail | 240 / colapsado 72, barra ativa 2 px | mesmo; atalho Home `Shift+Cmd+H` |
| Top bar | 56, voltar `Backspace` | 56, voltar `Cmd+[` |
| Player bar | 88, capa 52, SMTC | 88, capa 52, centro de now playing |
| Fila | painel 360, `size.queueHeader` 56 | mesmo; gesto de deslize fecha (decisão) |
| Tray | ícone na área de notificação, fechar minimiza (opcional) | sem bandeja; só dock (decisão) |
| Menu | File/Edit/View/Window/Navigation/Playback/Help | menus nativos de app macOS |

## Home

Componentes: fileiras de cards 152–178 (grande 285–316), cabeçalho de
módulo 40 com play 48, gap 56 entre módulos, topo 28. Estados: vazio
de coleção, sem mixes, feed vazio, offline, erro com retry. Atalhos:
busca `Ctrl+F` (macOS `Cmd+F`), Home `Ctrl+H`. Diferença: sem hero
editorial até fechar a decisão 3 de [decisions](decisions.md).

## Busca

Componentes: [search results](components/search-results.md), [tabs](components/tabs.md)
All/Tracks/Albums/Artists/Playlists, [context menu](components/context-menu.md).
Estados: inicial com recentes, carregando, sem resultado, erro, offline.
Diferença: campo usa AutoSuggestBox (Windows) e `.searchable` (macOS).

## Artista

Componentes: [artist header](components/artist-header.md) 440, top
tracks em [track row](components/track-row.md), discografia em grade,
bio com fonte. Estados: vazio, bloqueado, não encontrado, erro.
Diferença: nenhuma estrutural.

## Álbum

Componentes: [collection header](components/collection-header.md) 480,
capa 200–240, tabela de faixas 48, créditos em rota própria. Estados:
indisponível por região/assinatura, download bloqueado, não encontrado.
Diferença: nenhuma estrutural.

## Playlist

Componentes: mesmo [collection header](components/collection-header.md)
com dono e data de modificação; tabela de faixas; pasta opcional.
Estados: vazia com ação de adicionar, modificada em outro lugar
(aviso com recarregar), excluída (erro com voltar). Diferença:
arrasto para pasta usa API de cada plataforma.

## Biblioteca

Abas Albums, Artists, Playlists, Tracks, Videos, Mixes; ordenação por
coleção (data de adição, alfabética, artista, data de lançamento,
data de modificação). Linha 64 com capa 64/72 em layout de toque;
48/40 no desktop. Vazios por coleção com ação de favoritar. Diferença:
nenhuma estrutural.

## Fila

Componentes: [queue](components/queue.md), [track row](components/track-row.md).
Cabeçalho 56 com contador, embaralhar e limpar; reordenação por alça;
faixa atual sticky. Estados: vazia, embaralhada, erro de faixa.
Atalhos: abrir/fechar pela player bar, Escape fecha. Diferença: macOS
ganha gesto de deslize (decisão).

## Now playing

Takeover 50/50: capa 500–620; tabs Lyrics/Credits/Queue; fundo na cor
dominante (lightness ~30%) ou `color.nowPlayingTint`. Transporte com
seek ±10 s (`Shift+Ctrl+setas`), shuffle `Ctrl+S`, repetir, volume.
Badge bit-perfect reflete o formato real do dispositivo. Diferença:
teclas de mídia via SMTC (Windows) e centro de now playing (macOS).

## Letras e créditos

Componentes: [lyrics panel](components/lyrics-panel.md) e
[credits panel](components/credits-panel.md), largura máxima 560.
Estados: sincronizada, estática, buscando, sem letra, instrumental,
erro; créditos parciais com nota. Diferença: nenhuma estrutural.

## Configurações

Abas: Playback, Equalizer, Visualizer, Overlay, System, Account.
Playback: dispositivo de saída, qualidade, modo exclusivo (Windows;
macOS usa hog mode), normalizar volume, crossfade 0–12 s. System:
fechar para a bandeja, iniciar com o sistema, links de protocolo.
Account: perfil, idioma, sair. Estados: sem dispositivo (`SEM SAÍDA`),
dispositivo ocupado, formato recusado. Diferença: itens de janela e
bandeja só no Windows; macOS segue guidelines de Settings.

## Equalizador

Componentes: [equalizer](components/equalizer.md). 10 bandas ISO,
±15 dB, preamp ±12 dB, Q 0.2–10, 120 bins de espectro. Presets de
usuário com salvar/renomear; reset para resposta plana. Diferença:
nenhuma estrutural; controles usam Slider (Windows) e Slider nativo
(macOS).

## Visualizador

Componentes: [visualizer](components/visualizer.md), altura 160 ou
tela cheia. Modos barra e forma; congela sem áudio; reduced motion a
1 Hz. Diferença: render via Win2D (Windows) e Canvas/Metal (macOS);
contrato visual idêntico.

## Overlay e bandeja

Overlay: servidor local opcional com página transparente
(capa, título, artista, progresso) e JSON de now playing; porta
configurável com erro visível. Bandeja Windows: ícone com menu
(mostrar, tocar/pausar, próxima, sair); clique alterna a janela;
teclas de mídia continuam com janela oculta. macOS: sem overlay de
bandeja; overlay web idêntico (decisão: extra de barra de menu).

## Estados globais

Login (nativo + código em dispositivo), onboarding de artista,
offline, DRM/região, sem saída de áudio, atualização disponível.
Deep link para álbum, artista, playlist, faixa e vídeo por id.
