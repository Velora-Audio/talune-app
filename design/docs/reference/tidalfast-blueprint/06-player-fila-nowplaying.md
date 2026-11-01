# Player, fila, now playing, letras — tidalfast canônico

Fonte: `CIoudGuy__tidalfast`. Sem cópia de código; medidas e rótulos como evidência curta.

## 1. Player bar (rodapé fixo)

- Estrutura em 3 regiões: esquerda (capa + título/artistas + fonte + like + `...`), centro (transporte + seek), direita (fila, saída, volume, compact, pill qualidade). Ordem direita → esquerda: fila, saída, volume, compact, pill na extrema direita (`src/ui/player_bar.rs:1330-1333`).
- Altura: `PLAYER_BAR_HEIGHT = 88.0` (`src/theme.rs:274`). Reserva inclui flutuante: `reserved_height` = 88 + flutuante (`src/ui/player_bar.rs:234-235`). Fundo dark: `#1E1E1E` a 75% sobre página, linha branca 8% no topo (`src/ui/player_bar.rs:38-43`). Sobre now-playing fica transparente com fade `opacity .4s` (`src/ui/player_bar.rs:45-49`).
- Clique na área livre alterna now-playing (`Action::ToggleNowPlaying`, `src/ui/player_bar.rs:94-100`).
- Esquerda: capa com menu; título/artista; linha fonte (ícone link 12px + nome 12px) abre página origem (`src/ui/player_bar.rs:969-991`); coração segue padrão shuffle (branco cheio após like). Largura mínima de sobra p/ plugins: `LEAST_WORDS = 24.0` (`src/ui/player_bar.rs:942`).

## 2. Transporte + progresso

- Botões: shuffle e repeat 32px, anterior/play/próximo 40px, gap 8px (`src/ui/player_bar.rs:1017-1024`). Linha de botões centrada em `top + 32`, seek em `top + 67` (`src/ui/player_bar.rs:1004`, `:1208`).
- Ativo (shuffle/repeat/like): disco cinza `white_alpha(26)`, raio 16 (`src/ui/player_bar.rs:1046-1048`).
- Seek: largura `(width - 112)` clamp `120..704` (`src/ui/player_bar.rs:944-948`); 704pt com tempos ao lado quando há espaço (`src/ui/player_bar.rs:259-260`). Tempos 12px; dark: branco 35% (`alpha 89`, 160 sobre capa clara) (`src/ui/player_bar.rs:1206-1226`). Formato `m:ss` via `format_duration_ms`.
- Preview de seek mostra posição arrastada; confirma aplica `Seek(ms)`; local aplica volume contínuo, remoto só no release (`src/ui/player_bar.rs:1210-1216`, `:1477-1492` padrão idem p/ volume).
- Estados: `now: Option<NowPlaying>`; sem faixa → controles dim, sem pill, tempos `0:00`; `loading` no play; `can_control=false` desabilita (`src/ui/player_bar.rs:1005-1015`).

## 3. Volume + dispositivo

- Popup volume: `32×98`, sobe `112`, faixa `4×75`, fill `#242429` (`src/ui/player_utility.rs:18-23`). Speaker sozinho; popup abre sob hover/foco, persiste `0.5s` após sair (`VOLUME_LINGER`, `src/ui/player_utility.rs:15,101-112`). Roda do mouse ±5%, teclado `Cmd/Ctrl+↑↓` ±5, `M` mute (`src/ui/keys.rs:88-89`, `:185`; `src/ui/player_utility.rs:247,275`).
- Travado: bit-perfect fixa em 100% com tooltip; dispositivo remoto que recusa mostra tooltip próprio (`src/ui/player_bar.rs:1467-1510`).
- Saída (`sound_output`, `src/ui/player_utility.rs:342-346`): popover lista dispositivos, atual marcado, chave bit-perfect (exclusivo); trocar reinicia playback local. Detalhes em Settings → status `Bit-perfect · {formato} → {dispositivo} (exclusive)` ou motivo de fallback (`src/ui/audio_output.rs:40-101`).

## 4. Qualidade (pill)

- Só com playback local (`src/ui/player_bar.rs:1356-1358`). Clique abre Settings → Playback.
- Cores: teal `#16D8A7`, ouro `#FFD432`, lossy branco com brilho cinza `#CDCDCD` (`src/ui/quality_pill.rs:32-37`). Largura mín 121, máx 400 (`src/ui/quality_pill.rs:43`, `:97-155`). Fonte 12px (`src/ui/quality_pill.rs:117`).
- Rótulos por `tidal_engine::Quality`: `HI_RES_LOSSLESS / LOSSLESS / HIGH / LOW` (`src/ui/player_bar.rs:1420-1430`); detalhe soma `Bit-perfect` quando ativo (`src/ui/player_bar.rs:1360-1363`).

## 5. Fila (página + painel flutuante)

- Página `Queue` com abas `Queue | Recent` (`QueueTab`, `src/model.rs:344-348`; `src/ui/queue.rs:41-52`). Ações: salvar fila como playlist, limpar (`ClearQueue`), inserir/mover/remover (`QueueMany/InsertInQueue/MoveInQueue/RemoveFromQueue`). Reordenável só fila local (`queue_locally_reorderable`, `src/ui/queue.rs:140-143`); sem Web API/engine ao vivo para reorder global.
- Vazia: `"Queued tracks appear here."` (`src/ui/queue.rs:275`). Seção contexto (toca sozinho) separada da seção usuário com lixeira.
- Flutuante: `334` largura, `8` da borda direita, raio `12`, de `topbar + 4` até `player_bar + 20` (`src/ui/queue.rs:599-621`). Título `Play queue` + salvar + fechar; `History`; contexto + `Clear`; faixa atual; `Playing next` (`src/ui/queue.rs:657-663`). Fill `#171717` (TIDAL desktop), borda 1px `#2E2E2E`; sobre now-playing: preto 30% (`src/ui/queue.rs:757-779`). Animação: fade+deslize 40pt `opacity, transform .5s` (`src/ui/queue.rs:661-663`). drag-and-drop com scroll durante arraste (`src/ui/queue.rs:305-322`).
- Atalho `Q` mostra fila (`src/ui/keys.rs:192`).

## 6. Now playing takeover

- Abre por barra, `L`, ou faixa; fecha com chevron `Close`. Header topo-direita: pills de aba + expandir + chevron (`src/ui/now_playing.rs:360-390`, rect `left+24/right-22, top+chrome+15, h30`).
- Cobre janela acima da player bar; vídeo toca full-bleed em preto (`src/ui/now_playing.rs:49-50`, `:235-238`). Fundo = `player_background` (Blur/Color) + scrim; sempre paleta dark (`src/ui/now_playing.rs:234`).
- Layout: sem aba → capa centrada; com aba → capa `682→572` à esquerda + coluna conteúdo à direita; janela ≤1000 com fila aberta mostra só aba (`src/ui/now_playing.rs:125-133`). Painel entra de 40pt à direita `opacity, transform .5s … 50ms` (`src/ui/now_playing.rs:332-339`).
- Abas: `Similar tracks`, `Credits`, `Lyrics` (só com letra/erro/carregando) (`src/ui/now_playing.rs:194-212`). Estado vazio: `Nothing playing / Pick a track, album, or playlist` (`src/ui/now_playing.rs:316-324`).
- Capa grande com tilt (ver doc 07) e plugins Luna (`[data-test=new-now-playing]`, `src/ui/now_playing.rs:265-314`).

## 7. Letras (painel + fullscreen)

- Painel lateral segue faixa; fullscreen usa mesmo conteúdo (`src/ui/lyrics.rs:91`, `:368`). Linha cantada em destaque (branco, tamanho cheio); demais apagadas. Linha instrumental vazia mostra banda tocando (`src/ui/lyrics.rs:250-284`).
- Sincronizada: auto-scroll p/ linha ativa em `LINE_REST_AT`; scroll manual desliga follow e mostra `Sync Lyrics` p/ voltar (`src/ui/lyrics.rs:336-364`). Antes da 1ª linha nada destaca; sem timing segue por relógio (`src/ui/lyrics.rs:321-330`). `wake_for_next_line` agenda repaint.
- Sem rede: `You're offline`; falha com tentar de novo; skeleton 8 linhas (`src/ui/lyrics.rs:184-201`). Seleção de texto p/ copiar suportada (`src/ui/lyrics.rs:22-23`).
- Atalhos: `L` mostra letras, `Esc` sai do fullscreen (`src/ui/keys.rs:193-194`).

## 8. Créditos + contexto

- Aba Credits: papéis + pessoas, ano release e linha `℗` (`TrackCredits`, `src/model.rs:332-341`; `src/ui/now_playing.rs:351`).
- Página álbum Credits: abas `Credits | Info`; cards por faixa (nº, título, artistas sobre faixa + papéis) e `Additional Credits` (`src/ui/album_credits.rs:1-14`, `src/model.rs:314-322`).
- Menu faixa tocando (`playing_menu`, sem `Play next` como no TIDAL) traz `Credits` quando é a atual (`src/ui/menus.rs:1016-1027`, `:1120-1127`).

## 9. Compact mode (mini player)

- Janela própria sem decoração, always-on-top, capa preenchendo tudo (`src/ui/compact.rs:1-17`, `:106-125`). Tamanho default `320×320`, mín `200×200` (`src/settings.rs:278-280`). Lembra posição/tamanho (`src/ui/compact.rs:89-101`).
- Chrome some/fade `opacity .2s ease-out` sob ponteiro; gradiente preto 35% topo → 70% a partir de 65% (`src/ui/compact.rs:4-8`, `GRADIENT`). Fechar e letras: círculos foscos 32px a `12,12`, glifo 16px (`src/ui/compact.rs:6-10`).
- Bloco inferior `padding 24/20`: título bold 16 (14 se ≤280), coração some ≤280 (`NARROW`, `src/ui/compact.rs:44-45`); progresso 4px branco sobre branco 20% (`src/ui/compact.rs:530-573`); anterior/play/próximo 8px apart (`src/ui/compact.rs:10-12`); arrasta pelos 30px topo + capa (`src/ui/compact.rs:12-14`).
- Letras substituem bloco inferior: 25px semibold, laterais 24, topo 56, ativas cheias, demais 55%/90% (`src/ui/compact.rs:14-17`).

## 10. Atalhos e tokens

- Transporte: `Space` play/pause; `Ctrl/Cmd+←→` faixa; `Shift+←→` seek 10s; `M/S/R/Q/L` mute/shuffle/repeat/fila/letras (`src/ui/keys.rs:81-194`).
- Fonte: `theme::regular/medium/semibold/bold(size)`; pill/tempos 12px; títulos compact 16/14; letras compact 25px.
- Cores: `Palette{window,surface,text,secondary,dim,accent,accent_hover,on_accent,danger,warning}` (`src/theme.rs:10-25`); barra `#1E1E1E`; fila `#171717/#2E2E2E`; pill teal/ouro (§4).

## 11. WIP / não observado

- `src/card.rs`, `src/overlay.rs`, `src/transition.rs`, `src/viz/` **não existem** no ref — sem janela overlay dedicada nem card genérico; ver doc 07 p/ equivalentes (fundo, tilt, Luna canvas).
- Sem modo karaoke palavra-por-palavra; só linha ativa. Sem fila offline editável além de downloads.
