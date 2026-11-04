# Contrato de telas

Matriz de telas e estados do cliente único. Uma implementação Svelte 5 +
Tauri 2 serve Windows 11, macOS 13+, Android, iOS 16.4+ e Android TV. Layout e
componentes são os mesmos; diferenças ficam em entrada, janela e integração de
sistema.

Legenda de estado por tela: `pronto` (especificado), `parcial` (falta medida
ou comportamento), `decisão` (escolha do Talune).

## Shell

| Aspecto | Contrato |
| --- | --- |
| Janela | desktop com mínima 960 × 640; mobile em tela cheia; TV em 1920 × 1080 |
| Rail | 240 / colapsado 72, barra ativa 2 px; itens 40, submenu Coleção 9 itens, playlists 52 |
| Top bar | 56, voltar `Alt+Left` no desktop e gesto no mobile |
| Player bar | 88, capa 52, teclas de mídia pela integração do shell |
| Fila | painel 360, `size.queueHeader` 56 |
| Bandeja | desktop com bandeja; mobile sem bandeja |
| Menu | menu do sistema no desktop; menu interno no mobile e na TV |

## Home

Componentes: fileiras de cards 152–178 (grande 285–316), cabeçalho de
módulo 40 com play 48, gap 56 entre módulos, topo 28. Abas Para você,
Seleções dos Editores e Uploads ([home tabs](components/home-tabs.md));
abas de Editores e Uploads são `WIP` sem dado real. Atalhos em grade de
3 colunas (tile 60, arte 44) e grade compacta (linha 72, capa 56).
Estados: vazio de coleção, sem mixes, feed vazio, offline, erro com
retry. Atalhos: busca `Ctrl+F` (`Cmd+F` no macOS), Home `Ctrl+H`.
Diferença: sem hero editorial até fechar a decisão 3 de
[decisions](decisions.md).

## Explore

Componentes: [explore section](components/explore-section.md) com título
27, pills 46, grade de links 3×58 e tabelas de 5 linhas. Módulos Em
destaque, Gêneros, Humores, Décadas, New, Top e Vídeos com setas e "Ver
tudo" para página de dados. Estado: `WIP` sem backend no cliente; listas de
gêneros, humores e décadas vêm do servidor, sem lista fixa. Diferença:
nenhuma estrutural; abertura de módulo guarda o título da página.

## Busca

Componentes: [search results](components/search-results.md), [tabs](components/tabs.md)
All/Tracks/Albums/Artists/Playlists, [context menu](components/context-menu.md).
Estados: inicial com recentes, carregando, sem resultado, erro, offline.
Diferença: campo é um único componente de busca com foco por atalho.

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
arrasto para pasta usa a API do cliente.

## Biblioteca

Dez abas: Mixes e rádio, Playlists, Álbuns, Faixas, Vídeos, Perfis,
Compras, Salvar para depois, Baixados, Uploads. Cabeçalho padrão com
título 27, filtro 32 e grade 232; ordenação salva por página (data de
adição, alfabética, artista, lançamento, modificação). Linha 64 com capa
64/72 em layout de toque; 48/40 no desktop. Vazios por coleção com ação
de favoritar. Estados: Compras, Salvar para depois, Baixados e Uploads
são `WIP` sem backend. Diferença: nenhuma estrutural.

## Fila

Componentes: [queue](components/queue.md), [track row](components/track-row.md).
Cabeçalho 56 com contador, embaralhar e limpar; abas Fila e Recentes;
reordenação por alça; faixa atual sticky; flutuante candidato 334/r12
contra `size.queuePanel` 360 do contrato (ver [decisions](decisions.md)).
Estados: vazia com "As faixas na fila aparecem aqui.", embaralhada, erro de
faixa. Atalhos: abrir/fechar pela player bar (`Q`), Escape fecha.
Diferença: gesto de deslize fecha no mobile.

## Now playing

Takeover 50/50: capa 500–620 (`size.nowPlayingCover` 572 com aba);
tabs Letras/Créditos/Fila; fundo na cor dominante (lightness ~30%) ou
`color.nowPlayingTint`. Letras sincronizadas com follow e botão de
voltar; créditos com papéis e rota própria de álbum (`WIP` sem dado
real). Transporte com seek ±10 s (`Shift+Ctrl+setas`), shuffle `Ctrl+S`,
repetir, volume. Badge bit-perfect reflete o formato real do
dispositivo. Diferença: teclas de mídia vêm da integração do shell.

## Letras e créditos

Componentes: [lyrics panel](components/lyrics-panel.md) e
[credits panel](components/credits-panel.md), largura máxima 560.
Estados: sincronizada, estática, buscando, sem letra, instrumental,
erro; créditos parciais com nota. Diferença: nenhuma estrutural.

## Configurações

Abas: Playback, Equalizer, Visualizer, Overlay, System, Account.
Playback: dispositivo de saída, qualidade, modo exclusivo quando o motor
oferece (`hog mode` no macOS), normalizar volume, crossfade 0–12 s. System:
fechar para a bandeja, iniciar com o sistema, links de protocolo.
Account: perfil, idioma, sair. Estados: sem dispositivo (`SEM SAÍDA`),
dispositivo ocupado, formato recusado. Diferença: itens de janela e
bandeja variam por alvo desktop; mobile e TV não têm bandeja.

## Equalizador

Componentes: [equalizer](components/equalizer.md). 10 bandas ISO,
±15 dB, preamp ±12 dB, Q 0.2–10, 120 bins de espectro. Presets de
usuário com salvar/renomear; reset para resposta plana. Candidato:
±12 dB gráfico, ±24 dB paramétrico e 26+6 presets (`WIP` fora do contrato).
Diferença: nenhuma estrutural; controles usam o
[slider](components/progress.md) do kit.

## Visualizador

Componentes: [visualizer](components/visualizer.md), altura 160 ou
tela cheia. Modos barra e forma; congela sem áudio; reduced motion a
1 Hz. O contrato do Talune desenha o próprio visualizador. Estado: `WIP`
sem implementação. Diferença: render no WebView com canvas 2D ou WebGL;
contrato visual idêntico.

## Overlay e bandeja

Overlay: servidor local opcional com página transparente
(capa, título, artista, progresso) e JSON de now playing; porta
configurável com erro visível. Componentes:
[overlay](components/overlay.md) com fundo Blur/Color, scrim e modo
compacto 320×320 (`WIP` sem implementação). Bandeja no desktop: ícone com
menu (mostrar, tocar/pausar, próxima, sair); clique alterna a janela;
teclas de mídia continuam com janela oculta. macOS: sem bandeja
(decisão: extra de barra de menu). Overlay web idêntico nos alvos.

## Estados globais

Login por navegador + código em dispositivo, onboarding de artista,
offline, DRM/região, sem saída de áudio, atualização disponível.
Deep link para álbum, artista, playlist, faixa e vídeo por id.
