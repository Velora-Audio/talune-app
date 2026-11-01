# Menus, dialogs, toasts, erros, tray — tidalfast canônico

Fonte: `CIoudGuy__tidalfast`. Sem cópia de código; rótulos curtos como evidência.

## 1. Menus de contexto por entidade (`src/ui/menus.rs`)

Padrão: largura fixa `MENU_WIDTH`, cabeçalho (capa 38px + título + subtítulo + ícone), itens em ordem TIDAL + itens próprios. Cabeçalho usa item carregado quando disponível (`context_menu_with_head`, `src/ui/menus.rs:1422-1469`).

- Faixa (`track_menu`, `src/ui/menus.rs:1029-1145`): `Play next`, `Add to queue`, `Remove from queue` (só fila local própria), `Add to playlist…`, `Remove from playlist` (só playlist editável), like (My Collection), Save for Later, `Go to track radio`, `Go to album` (fora da página do álbum), `Credits` (só faixa atual → aba Credits), `Go to artist…`, Share…, Download, itens de plugin.
- Tocando (`playing_menu`, `:1018`): igual TIDAL, **sem** `Play next` (`:1016-1017`).
- Álbum/EP (`:1390-1392` + ramo `album`, `:1492-1534`): `Play now`, `Play next`, `Add to queue`, `Add to playlist`, like, Save for Later, artistas, Share, Download, `Credits` (página Credits do álbum), plugins. Faixas carregadas por prefetch ao abrir (`PrefetchPage`).
- Playlist (`:1397-1408` + ramo, `:1535-1560`): `Play now`, `Shuffle`, `Play next`, add, `Move to folder` (só biblioteca própria), dono: Save for Later + `Edit playlist` + `Collaborators` (selo `NEW`), + demais (share/download/plugins — continuação fora do trecho lido).
- Artista (`:1411-1415`): foto redonda + `Artist`; itens seguir/deixar de seguir (lê `is_saved` ao abrir, `:1445-1447`), rádio, share, bloqueio.
- Mix (`:1417-1420`): cabeça + play/add/share.
- Vídeo: diálogo Embed cobre track/album/playlist/mix/vídeo (`Dialog::Embed`, `src/model.rs:1288-1296`).
- `picked_menu` (`:1145`) e `share_submenu`/`add_to_playlist_menu` (`:483`, `:518`) reutilizados em listas.

## 2. Dialogs (`Dialog`, `src/model.rs:1286-1352`; `src/ui/dialogs.rs`)

Tipos: `Embed`, `CreatePlaylist`, `EditPlaylist`, `FolderName`, `Collaborators`, `ConfirmDeletePlaylist`, `ConfirmPlaylistDuplicates`, `Shortcuts`, `WhatsNew`, `ArtistBio`, `Blocked`, `Upload(...)`.

- Moldura (`show`, `src/ui/dialogs.rs:10-66`): overlay + cartão central; `Shortcuts` sem dim?; `ArtistBio/Blocked` e `WhatsNew` com variantes; `Upload` delega (`:107-134`). Fechar: `CloseDialog` (X, `Esc`, clique fora conforme tipo).
- Confirmação exclusão playlist: título 25px + X; pílulas Cancel/Delete 40px 14px (`confirm_pill`, `:909`, `:962-964`; uso `:134-181`). Perigo usa `danger`.
- Duplicatas (`ConfirmPlaylistDuplicates`): lista URIs duplicadas + posição; escolhe pular/adicionar (`:182-267`).
- Create/Edit playlist: nome, público, descrição, capa (`playlist_cover::Draft`); FolderName cria/renomeia pasta (+ `move_playlist`); Collaborators por `playlist_id`.
- Shortcuts: tabela de atalhos (ver doc 06 §10 + `keys.rs:170-237`).
- WhatsNew: notas desde `since`; ArtistBio: bio por id; Blocked: artistas/músicas com Unblock; Embed: `Copy embed code` (título/subtítulo/duração).
- Plugin `message_box` (`plugin_message_box`, `:579-583`): título + botões do plugin.
- Upload dialogs (`src/ui/uploads.rs:394-453`): `Organize`, `AddToExisting`, `MoveTrack`, `Edit`, `EditName`, `TrackDetails`, `ConfirmDeleteAlbum/Track`; larguras `530 / 480 / 570` (`dialog_width`, `:396-401`).
- Programa/permissão: `program_prompt` (`:323`), `permission_prompt` (`:473`) — primeira execução/consentimento.

## 3. Toasts (`src/ui/mod.rs:1256-1483`; `src/model.rs:1354-1413`)

- Vida: info `5500ms`, erro `8000ms` (`toast_life`, `:1258-1262`); fade `.5s ease` (`:1265-1266`); entrada desliza+fade `0.18s` (`TOAST_IN`, `:1303-1304`); gap `8px` (`TOAST_GAP`).
- Layout: cartões escuros arredondados centrados acima da player bar (`bottom_offset = reserved_height + 16`), mais novo embaixo, empilhados p/ cima sem sobrepor (`toast_stack`, `:1306-1318`; `:1320-1323`). Medidos no tamanho real com wrap antes de posicionar.
- Conteúdo: ícone + texto; info `CircleCheck/accent`, erro `CircleAlert/danger` (`:1429-1431`); botão ação opcional (`with_action(label, Action)`); contador `×n` p/ repetidos (`count`, `:1371-1372`). Hover pausa o relógio (`hover/held/hover_since`, `age()`, `toast_wake` 60s sob ponteiro).

## 4. Confirmações e destrutivos

- Excluir playlist/pasta, remover upload (álbum/faixa), sair sem salvar draft (Edit), duplicatas em add. Padrão: título + explicação + pílulas Cancel (neutra) / Delete/Add (perigo ou acento).
- Fila: `ClearQueue` direto (sem dialog) + `SaveQueueAsPlaylist` antes de limpar (oferta no painel, `src/ui/queue.rs:784-837`).

## 5. Erro / offline / DRM

- Offline: títulos `You're offline` / `Offline mode is on` (`src/ui/downloads.rs:34-42`); dicas `Only your downloads are available...` / `This needs a connection...` (`:44-72`); banner topo com `Turn off` (`offline_banner`, `:93-143`); nota `You're offline. Only downloaded tracks play until you reconnect.` (`:147-168`); páginas sem dado mostram `offline_blank` (`src/ui/mod.rs:689-692`).
- Falhas de carga: `error_row` com Retry + `Try again` (letras, filas, páginas). Letras distinguem offline × falha.
- Conteúdo bloqueado: faixa recusada por filtro explícito/IA não entra em fila (`queueable`, `src/ui/menus.rs:1045-1046`); página `blocked` dedicada (`Dialog::Blocked`).
- DRM/formatos: status de saída explica fallback (`Not bit-perfect: {motivo}`, resample, lossy em modo exclusivo — `src/ui/audio_output.rs:72-101`); sem dialog DRM separado observado.

## 6. Importação (uploads)

- Página Upload: grade de singles + pílula branca `+ Upload`; arrastar arquivos com `dialog.is_none()` abre `Organize` (`src/ui/uploads.rs:2-4`, `:31-48`); erro global `An error occurred while loading your uploads. Please try again later.` (`:89-96`).
- Fluxo: Organize (novos arquivos) → AddToExisting/MoveTrack/Edit/EditName/TrackDetails → confirma exclusão. Cobertura por dialog em `UploadDialog`.

## 7. Tray / menus nativos / mídia do SO

- App (engine, Web API, MPRIS, tray) sobrevive à janela; fechar p/ tray destrói janela e recria ao chamar (`src/entrypoint.rs:455-457`). Opções `tray:` no shell; `single_instance` entrega `NowPlaying` snapshot (`src/entrypoint.rs:251-254`).
- Windows: thumbnail toolbar 3 botões fixos (`COUNT = 3`, IDs `2/3/4` Previous/Play-Pause/Next; `src/thumbbar.rs:30-35`); segue tema claro/escuro do SO, não do app (`:19`); some com a taskbar ao ir p/ tray (`:9-10`).
- macOS: menu app (File, Edit, View, Playback, Window, Help) + Dock menu com Play/Pause, Next (`src/mac_menu.rs:1-55`); rótulo Dock alterna Play/Pause (`dock_play_pause_label`, `:33-35`); `set_playing` sincroniza (`:135`); notch/touchbar com guards (`mac_notch`, `mac_touchbar_crash_guard`).
- MPRIS/SMTC: superfície separada da thumbbar (`src/thumbbar.rs:4-7`).
- Teclas de mídia: `Space` + setas com modificadores (doc 06 §10); `seek 10s`, volume, faixa anterior/próxima.

## 8. Ações/atalhos por menu

- `PlayContext/ShufflePlay/PlayNextContext/OpenSongRadio/InsertInQueue/AddToQueue/RemoveFromQueue/MoveInQueue/ClearQueue/SaveQueueAsPlaylist/RemoveFromPlaylist/AddToPlaylist`, `ShowDialog/CloseDialog`, `ShowAlbumCredits/SetNowPlayingTab`, `SetOfflineMode`, `ExportEq`, `ShareActivity`, `OpenLink/OpenUri` (`Action`, `src/model.rs:1415+`; usos em `menus.rs`, `queue.rs`, `dialogs.rs`).
- Fonte: mesmos `theme::regular 12–14` p/ itens; cabeçalho título 14 + subtítulo dim; selo `NEW` em Collaborators.

## 9. WIP / não observado

- Sem menu `card.rs`/`overlay.rs` dedicados no ref (menus desenhados inline em `menus.rs`).
- Sem importação de playlist via arquivo (só upload de áudio + colar links `Ctrl+V` em playlist, `src/ui/keys.rs:213-214`).
- Sem diálogo de DRM dedicado; sem lixeira/recuperação de playlist excluída observada.
