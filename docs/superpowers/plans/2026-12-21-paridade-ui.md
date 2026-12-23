# Plan — paridade UI (RUN 2026-12-21-paridade-ui)

### Task P00: clippy verde no talune-tidal (chore pré-lots, base já vermelha)
Files: `crates/tidal/src/account.rs` (só ele; L1 provou tocar só `shell/mod.rs`).
Interfaces: nenhuma — colapsar o `if` aninhado apontado por `clippy::collapsible_if` (perfil/picture),
sem mudar comportamento. Prova pré-existência: `git log` mostra último toque em 08a9527, fora dos lots.
Failing test: `nix develop --command cargo clippy -p talune-tidal --all-targets -- -D warnings` passa.
Run: clippy no pacote + `cargo test -p talune-tidal`. Commit: `chore: clippy collapsible_if no talune-tidal (P00)`.

### Task P00b: clippy verde no talune-app (29 erros pré-existentes, toolchain 1.98)
Files: `crates/app/src/shell/mod.rs`, `globalmenu.rs`, `ui.rs`, `video_cover.rs`, `main.rs` (só linhas dos lints).
Prova de pré-existência: L1 tocou só hunks 58-100/317-323/1242-/1278-/1312-/1376-/4261-/4321-/4444-/8037-/11904-;
nenhum dos 29 erros está em linha adicionada pelo L1 (ex.: 8046 é o `if-let` antigo deslocado; 5168 era warning no `cargo check` da base).
Interfaces: mecânicos sem mudança de comportamento (collapsible_if ×6, sort_by_key ×3, let_unit_value ×2,
or_insert_with, clone-on-Copy, unnecessary-cast, elided lifetimes, filter_map→map, unused `this` → `_this`,
campo morto com `#[allow]` justificado); estruturais (type_complexity ×9, too_many_arguments ×2): alias de
tipo mínimo onde trivialmente seguro, senão `#[allow]` com justificativa escrita por site — reviewer julga.
Failing test: `nix develop --command cargo clippy --workspace --all-targets -- -D warnings` passa + suite verde
(prova de não-mudança de comportamento).
Run: gate completo. Commit: `chore: clippy talune-app 29 lints pré-existentes (P00b)`.

Spec: `docs/superpowers/specs/2026-12-21-paridade-ui-design.md`. Base: `feat/2026-12-21-paridade-ui`.
Lots (sequential, same-file): L1-sidebar (P03,P08,P13, ember-1.1) → L2-pages (P12,P09,P10,P11, spark-1.3)
→ L3-discovery (P01,P15,P04, spark-1.3) → L4-explore (P02, spark-1.3) → L5-player (P05,P14,P06,P07, spark-1.3)
→ L6-playback (P16, spark-1.3). Merge each lot into the integration branch before the next.

### Task P03: sidebar collection counts reload on login with pt-BR thousands
Files: `crates/app/src/shell/mod.rs`.
Interfaces: extract `fn carregar_contagens() -> Option<Contagens>` (from constructor block ~:1207-1218);
`fn recarregar_contagens(&mut self)` sets `contagens`; call in constructor + at start of `load_real`;
`fn formatar_contagem(u64) -> String` (pt-BR `.` separator) used when building `Contagens`.
Failing test: `formatar_contagem(1234567) == "1.234.567"` + Stats→Contagens mapping, in `mod tests_contagens`.
Run: `nix develop --command cargo test -p talune-app contagens` then full suite. Commit: `sidebar: contagem recarrega no login (P03)`.

### Task P08: sidebar header logo hides on hover when collapsed
Files: `crates/app/src/shell/mod.rs`.
Interfaces: field `sidebar_header_hover: bool` (near `seek_hover` ~:282-289); pure
`fn mostrar_expandir(recolhida: bool, hover: bool) -> bool`; header `h_flex` (~:4416) gets
`.on_hover` setting the field; when collapsed render logo only if `!hover`, chevron-right only if `hover`
(same ids/handlers); expanded unchanged.
Failing test: truth table (4 cases) in `mod tests_sidebar_header`.
Run: focused test then full suite. Commit: `sidebar: hover-swap do logo na recolhida (P08)`.

### Task P13: sidebar playlists single-line ellipsis
Files: `crates/app/src/shell/mod.rs`.
Interfaces: in `sidebar_playlist_row` (~:4293-4300) replace `.overflow_hidden()` with `.truncate()`;
same for title/subtitle in `sidebar_recent_row` (~:4234-4249). No unit test possible (no GPUI harness);
verify visually + `cargo check`.
Failing test: none (layout); report documents manual check. Run: full suite. Commit: `sidebar: playlists em 1 linha (P13)`.

### Task P12: remove detail eyebrow badge (album and playlist)
Files: `crates/app/src/shell/mod.rs`.
Interfaces: remove eyebrow block (~:7081-7086) in `fn detail`; optional pure
`fn eyebrow_do_detail(tipo: fake::CardTipo) -> Option<&'static str>` returning None for all non-artist,
used by both branches.
Failing test: `eyebrow_do_detail_sem_rotulo_para_playlist` — Playlist/Album/Mix/Track/Video → None, Artist → Some.
Run: focused test then full suite. Commit: `pages: eyebrow some no detail (P12)`.

### Task P09: album/artist detail layout parity with Svelte
Files: `crates/app/src/shell/mod.rs` (+ `i18n.rs` only if a pt/en/es string is missing).
Interfaces: `Shell.detail_album_meta: Option<talune_model::Album>`, cleared in `open_detail` reset (~:5286-5299),
filled from the fetched `api.album()` in album (~:5529-5535) and track (~:5361-5368) branches;
pure `fn meta_album(album: &Album, strings: &RailStrings) -> String` (year · N faixas · duration via `fmt_mmss`);
`fn detail`: centered info, meta line under subtitle, footer summary+copyrights for Album, column header
only when `tipo != Album`; `fn detail_artist`: gradient veil (`linear_gradient`), share icon-only (same id),
populars in 2 columns (`flex_wrap` + `w(50%)`).
Failing test: `meta_album_monta_ano_faixas_e_duracao` (with/without release_date).
Run: focused test then full suite. Commit: `pages: layout album/artista paridade svelte (P09)`.

### Task P10: artist bio last, photo stays Cover
Files: `crates/app/src/shell/mod.rs`.
Interfaces: move bio block (~:6820-6839) after similares (~:6855-6863, end of page); pure
`fn secoes_do_artista(...) -> Vec<SecaoArtista>` with fixed order; keep `ObjectFit::Cover`
(= center:center, document in a comment — no position API in vendored gpui).
Failing test: `ordem_bio_por_ultimo` (Bio after Discografia/Similares).
Run: focused test then full suite. Commit: `pages: bio no fim, foto center (P10)`.

### Task P11: discography rails with TidalGPUI view-all criteria
Files: `crates/app/src/shell/mod.rs`, `crates/app/src/i18n.rs` (Singles&EPs/Coletâneas pt/en/es).
Interfaces: `enum SecaoDiscografia{Albums,SinglesEps,Compilations}` + `struct DiscografiaSecao{kind,titulo,cards}`;
field `detail_disco: Vec<DiscografiaSecao>` replacing `detail_albums`; `open_detail` artist branch fetches
`artist_albums` with the 3 filters; pure `fn secoes_discografia(albuns,eps,comps,strings)` (empty sections out);
one `fake::Rail` per section via `rails_owned`; pure `fn ver_tudo_visivel(max_offset_x: f32) -> bool`
(`> 1.0`) replacing `cards.len() > 6`; fix `all_grid` to search `detail_disco` before `self.rails`.
Failing tests: `ver_tudo_visivel_so_com_overflow` (0.0/1.0→false, 188.0→true) +
`secoes_discografia_omitem_vazias_e_separam_filtros`.
Run: focused tests then full suite. Commit: `pages: discografia em trilhos (P11)`.

### Task P01: search parity (videos/uploads, did-you-mean, track list, top hit)
Files: `crates/app/src/shell/mod.rs`, `crates/app/src/fake.rs` (`card_of_video`), `crates/app/src/i18n.rs`.
Interfaces: extract `fn search_rails_v2(v2: &SearchResultsV2, filtro: &str) -> Vec<fake::Rail>` from
`search_rails_atuais`, adding `videos`/`uploads` branches; filter segmented extended to
Tudo/Álbuns/Artistas/Faixas/Playlists/Vídeos/Uploads; did-you-mean row (button sets query + reruns);
new `fn search_tracks_section(&self, tracks: Vec<DetailTrack>, cx)` reusing `rows_of` for tudo/faixas filters;
`search_failed: Option<String>` + loading/error/retry states (drop silent `if let`); top hit: type label,
160px cover, track opens album; drop catalog post-filter in catalog scope.
Failing test: `search_rails_v2_traz_videos_e_uploads` (titles/order for `tudo`, `videos`, `uploads`).
Run: focused test then full suite. Commit: `search: videos/uploads/did-you-mean/lista (P01)`.

### Task P15: home tabs ForYou/StaffPicks/Uploads
Files: `crates/app/src/shell/mod.rs` (only; `crates/tidal/src/pages.rs` ready).
Interfaces: `enum HomeTab{ForYou,StaffPicks,Uploads}` (default ForYou) + fields `home_tab`,
`home_editorial/home_uploads: Option<Vec<fake::Rail>>`, `home_tab_failed: Option<String>`;
`fn select_home_tab` + `fn carregar_home_tab(feed: HomeFeed, cx)` via `api.home_tab(feed)`;
pure `fn rails_da_aba(tab, para_voce, editorial, uploads) -> &[Rail]`; tab bar ids
`home-tab-for-you|-staff-picks|-uploads` with click (Uploads no longer navigates to `View::Uploads`).
Failing test: `rails_da_aba_escolhe_o_feed_da_aba` (each tab → its rails, None → empty).
Run: focused test then full suite. Commit: `home: abas funcionais (P15)`.

### Task P04: recent additions + feed as grouped list
Files: `crates/app/src/shell/mod.rs`, `crates/app/src/fake.rs`, `crates/app/src/i18n.rs` (week groups).
Interfaces: `load_collection` `"recentes"` branch switches `recently_played(30)` →
`favorite_albums(0,100)` via pure `fn cards_de_adicoes_recentes(page: &Page<Album>)`;
feed: replace `feed_rails` with `feed_data: Option<Feed>` + `feed_failed: Option<String>`;
new `fn feed_row(...)` (64px, cover 48, unseen dot, E badge, click → album/mix detail) +
pure ported `fn feed_group_of(date: &str, today: Date, zone: Tz) -> usize` (jiff);
groups This/Last week/This month/Older; remove orphaned `rails_from_feed` in fake.rs.
Failing tests: `feed_group_usa_semana_local` (2026-11-30T01:00Z America/Sao_Paulo, Monday → group 1) +
`cards_de_adicoes_recentes_mapeia_favoritos`.
Run: focused tests then full suite. Commit: `feed+recentes: lista agrupada (P04)`.

### Task P02: Explore screen (pills + links + shelf subpages)
Files: `crates/app/src/shell/mod.rs` (main; `fake.rs` only if `rails_from_shelves` needs a per-shelf variant).
Interfaces: fields `explore_shelves: Vec<Shelf>`, `explore_failed: Option<String>`;
`fn carregar_explore(&mut self, cx)` on `go_to(View::Explore)` via `api.page_shelves("pages/explore")`;
new `fn shelf_modules(&self, shelves, cx)` dispatching on `shelf.layout`: `fn pill_module`
(horizontal scroll + arrows, 80% paging, `rail_scrolls` handle) and `fn link_module` (3-col grid,
`fn link_icon(title, path, named) -> &'static str` ported) + `fn links_da_shelf`;
`PageLink`/`shelf.more` → new `View::ShelfPage{title,path}` + fields/loader/render via `shelf_modules`.
Failing test: `links_do_explorar_e_icones` (pairs + keyword icons, mirroring GPUI `links_wear_tidal_s_icons`).
Run: focused test then full suite. Commit: `explore: pills+links+subpaginas (P02)`.

### Task P05: player icons single token 24px
Files: `crates/app/src/shell/mod.rs`, `crates/app/src/theme/tokens.rs`.
Interfaces: `size::PLAYER_ICON: f32 = 24.0` (+ `tokens_match_css` assert); pill transport
(shuffle/prev/next/repeat/play) and volume/queue via `icon_sized(name,tint,size::PLAYER_ICON)`;
same token in `transport_row`; heart/dots stay 20px.
Failing test: `tokens_match_css` covers `PLAYER_ICON == 24.0`; no literals left (grep).
Run: `nix develop --command cargo test -p talune-app tokens` then full suite. Commit: `player: icones 24px (P05)`.

### Task P14: queue as aside above the bar
Files: `crates/app/src/shell/mod.rs`.
Interfaces: remove `queue_panel` from outer `h_flex` (~:11781); mount inside content column as
`absolute().top(size::TOP_BAR+12).bottom(queue_bottom_offset(player_mode)).right(12)` via pure
`fn queue_bottom_offset(player_mode) -> Pixels` (compact → PLAYER_BAR+12, full → pill height+12);
panel becomes card (`w(QUEUE_PANEL) rounded border bg`) with `overflow_y_scroll` + new
`queue_scroll: ScrollHandle` + close button clearing `queue_open`; content-scroll gains
right breathing room `QUEUE_PANEL+24` while open. Toggles unchanged.
Failing test: `mod tests_queue_layout` on the pure helper (both modes above bar height).
Run: focused test then full suite. Commit: `player: queue como aside (P14)`.

### Task P06: drag sliders with preview+commit on both bars
Files: `crates/app/src/shell/mod.rs` (only).
Interfaces: payloads `SeekDrag`/`VolumeDrag`; `seek_track` (~:10705), pill seek (~:10495),
pill volume (~:10598), popup rail (~:11341): `on_mouse_down` starts preview
(`seek_preview: Option<f32>`), `on_drag_move` updates via pure `fn fraction_at(bounds, position) -> f32`,
seek commits once on `on_mouse_up`/`on_mouse_up_out` (`Command::Seek`), volume commits live per move;
remove root drag branches (~:11583-11644, keep popup hover mgmt); popup `bottom(76)` → `bottom(64)`;
pill seek: drop `mt/mb -6`.
Failing test: `mod tests_sliders` on `fraction_at` (edges, middle, clamp, zero size) + axis-by-element.
Run: focused tests then full suite. Commit: `player: sliders com drag (P06)`.

### Task P07: actual quality badge + popover on both bars
Files: `crates/app/src/shell/mod.rs`, `crates/app/src/play.rs` (engine untouched).
Interfaces: `ActualQualityShared = Arc<Mutex<Option<(u64, AudioQuality)>>>` in `play.rs` (next to
`QualityShared`); `TidalResolver` records `(track.id, *tier)` on success; `Shell.actual_quality`
set on Started (id match), cleared on QueueChanged-new/Stopped; `quality_label()` becomes pure over
`(actual, stream_format)` (format wins; else `actual.label()`; else empty slot); `selo_hi_res`
derives from actual tier with `color::QUALITY_*`; one `quality_popover(cx)` anchored on both bars
(pill gains `pill-quality` id + click; drop cycle ~:11402): title "Qualidade atual: X", 4
`AudioQuality::ALL` options with requested marked, click writes `settings.quality` + `quality_shared`;
closes on toggle/Escape/outside-click (bounds pattern).
Failing tests: `mod tests_quality` (format wins; actual=High+requested=Lossless shows HIGH; none→empty) +
`resolver_records_actual_tier_when_downgrading` in `play.rs`.
Run: focused tests then full suite. Commit: `player: qualidade real + popover (P07)`.

### Task P16: collection shuffle plays the full liked list
Files: `crates/tidal/src/collection.rs` (helper + test), `crates/app/src/shell/mod.rs` (load + buttons).
Interfaces: `pub async fn favorite_tracks_all(&self) -> Result<Vec<model::Track>, ApiError>`
(pages `favorite_tracks(offset,100)` via `next_offset()` while `has_more()`, 20_000 defensive ceiling,
any page error fails whole read); `load_collection` `"faixas"` uses it; pure
`fn faixas_da_colecao(&self) -> Vec<DetailTrack>` (explicit filter + sort); header buttons
`lib-play`/`lib-shuffle`: set shuffle + `Command::Shuffle(true)` + `play_context(full, Beginning,
"talune://library/faixas")` (no UI pre-shuffle).
Failing tests: `favorite_tracks_all_pages` (3 scripted pages, 5 ids in order, 3 GETs with right offsets) +
`faixas_da_colecao` filter/sort over full list.
Run: focused tests then full suite. Commit: `playback: shuffle lista completa (P16)`.

### Task P17: fullscreen NowPlaying (layout TidalFast, animada 1280 + fps nativo)
Files: `crates/app/src/shell/mod.rs`, `crates/app/src/video_cover.rs` (+ `crates/model/src/video.rs` only if needed).
Interfaces: `now_playing()`: cover side = `min(altura*0.667, largura-210)`, `rounded(0)` + shadow, background =
same cover full-bleed + `backdrop_blur(px(28))` + scrim (replaces opacity/0x99 blocks); remove `seek_track` +
`transport_row` from the view; player bar/pill hide ONLY the thumbnail when `view == NowPlaying`
(`cover_shown` mirror); `loop_url(uuid, enabled, 1280)` + `loop_images` without downscale for NowPlaying
(256 MB byte cap, cut from the end); `new_with_fps`/`decode_to_loop` use native mp4 fps (fallback 30).
`DETAIL`/`PLAYER` paths unchanged.
Failing tests: `loop_url_now_playing_pede_maximo` (URL has 1280x1280, not 320);
`loop_images_preserva_nativo_fullscreen` vs `..._reduz_barra`; `fps_nativo_sem_cap` (native 60 kept);
shell: fullscreen with loop paints big cover + bar without thumbnail (both `cover_shown` branches).
Run: focused tests then full suite. Commit: `fullscreen: layout TidalFast + animada max (P17)`.

### Task P18: lyrics (LRCLIB + cache, panel, now-playing tab, follow spring)
Files: `crates/model/src/lyrics.rs`, `crates/tidal/src/lrclib.rs` (new), `crates/tidal/src/lyrics.rs`,
`crates/tidal/src/lib.rs`, `crates/tidal/Cargo.toml`, `crates/platform/src/paths.rs`,
`crates/app/src/shell/mod.rs`, `crates/app/src/shell/lyrics_follow.rs` (new).
Interfaces: `Lyrics::active_line` + `until_next_line` (ported); `LyricsQuery` + `fetch` (exact /get →
ranked /search, clean/score/pick, 2s/5s retry on 429/5xx/timeout, `Cached{found}` 30d TTL, sha1 key);
`TidalApi::lyrics_full` (disk `tidal-{id}.json` → TIDAL → LRCLIB, caches Nones, keeps TIDAL empty-line
filter and LRCLIB ♪); `AppDirs::lyrics_cache_dir`; shell swaps `lyrics: Vec<String>` for full state
(`lyrics/lyrics_track/lyrics_loading/lyrics_failed/lyrics_panel_open/lyrics_following/now_lyrics_open`),
stale-response guard kept; `lyrics_panel` (560px) + `lyrics_content(fullscreen)` (skeleton/empty/
instrumental/error+retry, clickable seek, ♪, rtl); `toggle-lyrics`/`pill-lyrics` ids; now-playing "Letras"
tab; follow spring port (omega 11, 2pt hysteresis, rest 0.25, 19px panel / 28–42 fullscreen).
Failing tests: model borders; lrclib rank/cache/never-cache-busy; `lyrics_full` fallback + negative cache;
follow spring ports; shell toggle/stale-guard/♪/instrumental.
Run: focused tests then full suite. Commit: `lyrics: LRCLIB+painel+follow (P18)`.
Lots: L7-fullscreen (P17, spark) → L8-lyrics (P18, spark; sliceable: model+LRCLIB → panel → follow).

### Task P19: last.fm crate + auth + scrobble (svelte nunca teve chave; TidalFast não tem)
Files: `crates/lastfm/src/lib.rs` (new), `Cargo.toml` + `crates/lastfm/Cargo.toml`, `crates/app/src/settings.rs`,
`crates/app/src/session.rs` (ou `lastfm_auth.rs` novo), `crates/app/src/shell/mod.rs`.
Interfaces: `LastFmClient::new(key, secret)`, `api_sig`, `get_token/get_session/update_now_playing/scrobble_batch`;
`LastFmSession` load/save/clear no `KeyringStore("talune")` chave `lastfm_session`; `should_scrobble`,
`PendingScrobble`, fila JSON `dirs.data/lastfm_queue.json` (cap 200, batch 50, retry exponencial);
`settings.lastfm_enabled` (default false) + `lastfm_key` (settings) / secret só keyring (campos em Ajustes);
shell arma em `QueueChanged`, checa no poll 250ms (timestamp = início), `lastfm_login()` → URL + poll
`get_session` 5s/300s, logout limpa tudo.
Failing tests: `api_sig_matches_reference_vector`, `should_scrobble_halves_and_caps`,
`secret_never_in_error_or_debug`, `scrobble_arms_once_and_never_without_metadata`.
Run: focused tests then full suite. Commit: `lastfm: crate+auth+scrobble (P19)`.
Lot: L9-lastfm (P19, spark).

### Task P23: loop da capa animada em streaming (vídeo completo, max res/fps, RAM limitada)
Files: `crates/app/src/video_cover.rs` (novo `CoverStream`, testes), `crates/app/src/shell/mod.rs`
(timer/spawn consomem quadros sob demanda).
Diagnóstico (evidência, não re-derivar): `decode_loop_frames_cancelavel` para em `MAX_LOOP_FRAMES=330`
(`video_cover.rs:616,629,645,649`) — a 60fps, 5,5s de um clipe de 10s; `loop_images_fullscreen`
corta de novo com `.take(cabem)` para 256MB (`:744-746`) — 1280² RGBA ≈ 6,25MB/quadro → ~41 quadros
≈ 1,4s em loop no NowPlaying. O timer (`frame_index_at % len`) só repete a tira truncada.
Interfaces: trocar tira pré-carregada por streaming — `CoverStream` guarda NALs demuxados + decoder +
posição; `fn next_frame(&mut self) -> Option<Arc<RenderImage>>` decodifica para frente; a shell puxa
os quadros devidos pelo relógio (catch-up sem acumular, mesma semântica de `frame_index_at` sobre a
duração cheia); no wrap, reset no primeiro IDR; buffer pequeno (decode-ahead limitado), descarta para trás.
`MAX_LOOP_FRAMES` e o corte `.take(cabem)` somem do caminho do streaming (detail usa o mesmo desenho;
`LOOP_STORE_PX` segue só se algum caminho pré-carregado restar — preferir streaming em todas as superfícies).
Mantém cancelamento na troca de faixa e `None`→capa fixa em qualquer falha.
Failing tests (TDD): stream fake de 600 quadros → os 600 aparecem ao longo do tempo dentro do orçamento
de bytes; wrap recomeça do quadro 0; cancelamento no meio devolve vazio; fps nativo preservado.
Run: focused tests then full suite. Commit: `fix: loop animado em streaming, vídeo completo (P23)`.
Lot: L11-stream (P23, spark).

### Task P24: cache em disco dos mp4 + limite em GB nas settings (porte de `image_cache.rs`)
Files: `crates/app/src/video_cover.rs` (leitura via cache), novo `crates/app/src/cover_cache.rs`
(ou módulo equivalente), `crates/app/src/settings.rs`, UI de Ajustes, `crates/platform/src/paths.rs`.
Referência provada, duas pontas (ler, não copiar cegamente):
(a) motor: TidalGPUI/source commit `bff96c0` "cache de capas em disco com LRU, teto e prefetch" —
`crates/app/src/image_cache.rs` (814 linhas: LRU por mtime, teto, prefetch);
(b) produto: talune-client Svelte — bloco "Armazenamento em disco das capas" + "Limpar cache de capas"
(`capas.armazenamento`, `routes/Settings.svelte` + `settings.test.ts:343`, orçamento na wire 1.19
`talune-protocol`: `cover.quality` depreciado, cache ligado na 1.19 — ver commits `146d776`/`50de41f`).
Interfaces: cachear os BYTES do mp4 (não os quadros: 1280p/10s ≈ poucos MB) em `cache/video-covers/`,
chave `uuid+size`; `fn obter(url, http, cache_dir, max_bytes) -> bytes` com LRU por mtime e evicção
enquanto passar do teto; settings `cover_cache_max_gb: f64` + `cover_cache_unlimited: bool`
(0/sem-limite = nunca evictar) + botão "Excluir tudo" + tamanho atual exibido; P23 passa a ler
do cache (sem re-download; decode continua em streaming).
Failing tests (TDD): evicção LRU respeita o teto (fixture com 3 arquivos, cap para 2, o mais velho cai);
`unlimited=true` nunca evicta; purge esvazia o dir; chave inclui size (1280 ≠ 320).
Run: focused tests then full suite. Commit: `feat: cache em disco das capas animadas + limite (P24)`.
Lot: L12-cache (P24, spark; DEPOIS do L11 — mesmos arquivos).

### Task P25: persistir tier da última faixa e usar como fallback do selo (pílula nunca vazia-bordada)
Files: `crates/app/src/shell/mod.rs` (label/popover), `crates/app/src/play.rs` ou ponto onde o tier
real resolve (gravar), `crates/library` (SQLite: nova chave `meta.last_quality_tier`), `i18n.rs`
(título "Última qualidade" vs "Qualidade atual").
Contexto: no boot/sem stream, `actual=None` rende pílula bordada vazia (screenshot). Guardar o tier
resolvido (`AudioQuality`) a cada `Started` com sucesso; no boot, carregar do banco; `quality_label`
usa atual > salva > vazio (slot reserva, sem borda, como D10); cor sempre derivada do tier via
`color::QUALITY_*` (nunca persistida). Popover mostra "Última qualidade: X" quando for a salva.
Failing tests (TDD): round-trip tier→banco→label (salva HIGH, reinicia estado, label mostra HIGH);
sem nada salvo e sem stream, selo não renderiza borda.
Run: focused tests then full suite. Commit: `fix: fallback do selo com último tier do banco (P25)`.
Lot: L13-quality-persist (P25, ember; DEPOIS do L12 — shell/mod.rs).

### Task P26: playlists da sidebar em scroll próprio (nav/coleção fixos)
Files: `crates/app/src/shell/mod.rs` (só ele).
Contexto: `sidebar-nav` (`~5241-5246`, `flex_1` + `overflow_y_scroll`) rola nav + coleção + recentes +
playlists juntos; com muitas playlists a rolagem empurra/cobre a Coleção. `secao_playlists` é montada em
`~5095-5129` e anexada em `~5346`.
Interfaces: novo campo `sidebar_playlists_scroll: ScrollHandle` no Shell (+ init); embrulhar SÓ
`secao_playlists` em `div().flex_1().min_h_0().overflow_y_scroll().track_scroll(&scroll)` com o título
da seção fixo acima da área rolável (título fora do scroll, lista dentro); nav/coleção/recentes/settings
permanecem fora de qualquer scroll interno (o `sidebar-nav` externo perde o scroll ou vira fallback).
Failing test: sem harness de layout — segue o padrão P13/P14 (helpers puros se houver + verificação manual
descrita no report: 30 playlists → só a lista rola, Coleção e Ajustes sempre visíveis).
Run: `cargo check + cargo test` then full suite. Commit: `fix: playlists em scroll próprio (P26)`.
Lot: L13-fallbacks (P25+P26, ember; DEPOIS do L12 — shell/mod.rs).

### Task P27: Ajustes na foto do usuário + barra full-bleed (pill flutuante)
Files: `crates/app/src/shell/mod.rs` (só ele; topbar, sidebar e montagem da barra).
Contexto: Ajustes hoje é `nav-settings` no fundo da sidebar (`~5364-5373`); a barra/pill são absolutas
dentro da coluna de conteúdo (`~14978-14999`), então a sidebar desce até o fundo ao lado delas.
Interfaces: (1) remover `nav-settings` da sidebar; abrir Ajustes pela foto/iniciais do usuário na topbar
(mesmo handler/destino, novo id, ex. `user-menu-settings`); (2) barra padrão vira full-bleed: sai da
coluna e monta absoluta `left(0).right(0).bottom(0)` na raiz (sidebar termina acima dela), mantendo
`queue_bottom_offset` coerente; (3) pill (decisão do orquestrador): flutuante centralizada com margens
laterais, overlay sem empurrar layout (a barra full-bleed já ocupa o fundo) — `left/right` com inset +
`bottom` acima da borda, mesma altura de hit atual.
Failing test: sem harness de layout — helpers puros onde houver + verificação manual no report
(Ajustes some da sidebar e abre pela foto; barra ocupa a largura total incl. sob a sidebar; pill
flutua centralizada sem cortar queue/popovers).
Run: `cargo check + cargo test` then full suite. Commit: `feat: ajustes na foto + barra full-bleed (P27)`.
Lot: L14-chrome (P27, spark; DEPOIS do L13 — shell/mod.rs).

### Task P28: linhas da Fila (e feed) em 1 linha com ellipsis
Files: `crates/app/src/shell/mod.rs` (só ele).
Contexto: P13 aplicou `.truncate()` nas playlists/recentes do sidebar, mas as linhas do painel da Fila
(aside, `queue_panel`) e do feed (`feed_row`) continuam quebrando título/subtítulo em várias linhas.
Interfaces: aplicar `.truncate()` (com `flex_1`/`min_w_0` já existentes) nos títulos/subtítulos das rows
da Fila e do feed — mesmo padrão de `sidebar_playlist_row` (P13) e `library_row` do TidalGPUI.
Failing test: sem harness de layout — padrão P13/P14 (helpers puros se houver + verificação manual no
report: título longo → 1 linha com "…").
Ponto de partida: testes RED já escritos pelo run anterior em
`.superpowers/sdd/2026-12-21-paridade-ui/salvage/p28-testes-interrompidos.patch` — ler o patch,
julgar se os asserts estão certos e reaproveitar o que prestar; nada de aplicar às cegas.
Run: `cargo check + cargo test` then full suite. Commit: `fix: rows da fila/feed em 1 linha (P28)`.

### Task P29: cor do selo segue a mesma precedência do rótulo (formato vence)
Files: `crates/app/src/shell/mod.rs` (+ teste), `crates/app/src/theme/tokens.rs` só se faltar token.
Diagnóstico (evidência): `quality_label_of` mostra o formato PCM (`16-BIT 44.1 KHZ`) quando há
`stream_format`, mas a cor (`pill-quality` `:13874-13880`, barra `:14670-14683`) usa só
`selo_hi_res()` = `actual == HiResLossless` — texto e cor com precedências diferentes, daí PCM 16/44.1
dourado. Referência: TidalGPUI `quality_pill.rs:57-68` (cor por tier real).
Interfaces: nova função pura `fn quality_color_of(actual: Option<AudioQuality>, stream_format: Option<(u32,u32)>) -> u32`:
com formato → Lossless teal (`QUALITY_LOSSLESS_STROKE`? usar o par tint/stroke existente) salvo se
hi-res de verdade (bits>=24 ou taxa>48000 → `QUALITY_HI_RES`); sem formato → `actual` mapeado por tier
(HiResLossless/HiRes→gold, Lossless→teal, resto→ACCENT? seguir TidalGPUI); usar nos 3 call sites
(pill border+text, barra border+text) no lugar do ternário `selo_hi_res`.
Failing tests (TDD): `(None, Some((16,44100)))` → teal, não gold; `(HiResLossless, Some((16,44100)))` → teal
(formato vence); `(HiResLossless, None)` → gold; `(None, None)` → cor neutra/slot.
Run: focused tests then full suite. Commit: `fix: cor do selo segue formato+tier (P29)`.
Lot: L13-fallbacks vira (P25+P26+P28+P29, ember; DEPOIS do L12 — shell/mod.rs).

### Task P30: matriz de distribuição (homebrew, tar, flatpak, Windows, mac, musl, nix)
Files: `packaging/` (novo: `homebrew/` fórmulas, `flatpak/` manifest, `windows/` NSIS/portable-zip,
`macos/` bundle+dmg scripts, `musl/` notas+target), `flake.nix` (outputs por sistema), `scripts/` (build da matriz),
docs de release. NÃO mexe em código do app (só packaging; se o build musl exigir cfg, task separada).
Decisões do autor (fechadas): tap DENTRO do talune-app (`packaging/homebrew/`); mac ad-hoc + instrução de
quarentena (sem identidade Apple neste run).
Interfaces: (1) `packaging/homebrew/talune.rb` (formula, bottle linux/mac?) + Cask com .app ad-hoc;
(2) tarball linux `talune-<ver>-x86_64-linux.tar.gz` (bin + .desktop + ícone + LICENSE);
(3) manifest flatpak (`com.talune.client`, runtime Freedesktop 23.08+, módulos: toolchain rust + deps do flake);
(4) Windows: cross `x86_64-pc-windows-gnu` + zip portable (instalador NSIS só se trivial; senão documentar);
(5) macOS: bundle `.app` (Info.plist, ícone icns a partir do svg) + `.dmg` ad-hoc + nota de quarentena;
(6) musl: target `x86_64-unknown-linux-musl`, documentar limites (áudio ALSA dinâmico? quais crates caem);
validar `cargo check` musl ao menos; binário estático onde viável;
(7) flake OFICIAL no repo: `packages` por sistema (`x86_64-linux`, `aarch64-linux`?, `x86_64-darwin`,
`aarch64-darwin`) + `apps`, mantendo o `flake.nix` atual como base; + `docs/nix.md` com instruções para
OUTROS nixes: NixOS (`nix run`/`nix build`), outras distros Linux com nix (single/multi-user + `nix-ld`
se precisar), nix-darwin (`nix run` no mac); o que cada comando entrega e pré-requisitos.
Failing tests: `scripts/check-matrix.sh` (novo): valida manifestos (flatpak-builder --show-manifest?
`flatpak-builder-lint` se houver; `ruby -c` na fórmula; `plutil` no Info.plist; tar lista conteúdo;
`file` no binário musl = static). Sem rede de release: sem upload, só artefatos locais.
Run: check-matrix + `nix flake check`. Commit: `packaging: matriz homebrew/tar/flatpak/win/mac/musl (P30)`.
Lot: L15-packaging (P30, spark; DEPOIS de tudo — builds pesados, máquina livre).

### Task P30b: flake oficial por sistema + docs/nix.md (ficou de fora do L15)
Files: `flake.nix`, novo `docs/nix.md`. NÃO mexe em código do app.
Contexto: o L15 entregou a matriz (homebrew/tar/flatpak/win/mac/musl + check-matrix), mas o requisito de
flake oficial + guia entrou no brief DEPOIS do lote fechar (`docs/nix.md` não existe; `flake.nix` só tem
`packages.default` + `apps.default` para o sistema local).
Interfaces: `packages` por sistema (`x86_64-linux`, `aarch64-linux`, `x86_64-darwin`, `aarch64-darwin` —
só os que avaliam sem binário cruzado; documentar os não cobertos) + `apps` por sistema; `docs/nix.md`
com instruções para OUTROS nixes: NixOS (`nix run .` / `nix build .#talune`), outras distros Linux com
nix (single/multi-user, flakes habilitados, `nix-ld` se precisar), nix-darwin; pré-requisitos e o que
cada comando entrega.
Failing test: `nix flake check` verde + `nix flake show` lista os outputs; docs revisadas contra os
comandos reais (rodar `nix build .#talune --dry-run`? se a rede/máquina permitir, senão marcar como
não-verificado no report).
Run: `nix flake check` + suite rápida. Commit: `packaging: flake por sistema + docs/nix.md (P30b)`.
Lot: L16-flake (P30b, ember; arquivos disjuntos — pode rodar junto dos recons).

### Task P20: accent do SO sem crate (snapshot nativo + global + watch)
Files: `crates/app/src/theme/native.rs` (novo), `theme/mod.rs`, `theme/tokens.rs`, `settings.rs`,
`shell/mod.rs` (pontos ACCENT + linha em Ajustes + `set_background_appearance` no toggle), `main.rs`,
`crates/app/Cargo.toml` (só se `windows`/`objc2`/`zbus` diretas entrarem).
Interfaces: `NativeSnapshot{dark, accent: Option<u32>}` + `snapshot()` (nunca falha; sem fonte → brand);
parsers puros por fonte (portal color-scheme/accent-color, kdeglobals ColorScheme, UISettings Accent+Foreground+luminância, NSColor+AppleInterfaceStyle); global GPUI `NativeTheme` + `accent_or_brand(cx)`;
`init(cx, snapshot, accent_enabled)`; watcher guard em `main.rs` (portal SettingsChanged/zbus, NSDistributedNotification, re-leitura no `appearance_changed`); setting `accent_system: bool` default false + linha em Ajustes.
Failing tests: `native_snapshot_sem_fonte_cai_para_brand`, `accent_derivados_preservam_alpha`, parsers (dark/accent/None), `accent_system` roundtrip + default false em JSON antigo.
Run: focused tests then full suite. Commit: `feat: accent do SO sem crate nova (P20)`.
Lot: L17-theme (P20, ember; DEPOIS do L16).

### Task P21: tray gpui-tray 0.3.0 (spike + instalar + fechar-para-bandeja)
Files: `crates/app/Cargo.toml` (spike primeiro!), `crates/app/src/tray.rs` (novo), `main.rs`, `shell/mod.rs`,
`settings.rs`, `THIRD-PARTY.md`, `Cargo.lock`.
Interfaces: spike = só a dep `gpui-tray = "=0.3.0"` + `cargo check` nas 3 plataformas do flake; se quebrar no gpui-pre 0.3.14 vendorizado → parar e reavaliar (sem fork nesta task). Passando: actions `AbrirJanela/AlternarReproducao/Proxima/Anterior/SairDoApp`; `instalar()` com menu de `globalmenu::montar` via Global espelho; `main.rs`: `mostrar_janela()` reutilizável, `QuitMode::Explicit` quando ligado, `--minimized`, handlers; `fechar_ou_esconder` (minimize MVP) + `on_window_should_close`; `fechar_para_bandeja: bool` default false; ligar `instance::claim` + `autostart::sync`; `globalmenu.rs` INTOCADO.
Failing tests: `menu_bandeja_reflete_estado` (labels/enabled por estado) + gate manual de compilação + matriz visual real.
Run: focused tests then full suite. Commit: `feat: tray gpui-tray pinado (P21)`.
Lot: L18-tray (P21, spark; DEPOIS do L17 — mesmo shell/mod.rs).

### Task P22C: última reprodução completa no DB (posição+fila, sem autoplay)
Files: `crates/library/src/now_playing.rs`, `crates/app/src/shell/mod.rs`, `crates/app/src/settings.rs` (remove `last_track`).
Interfaces: `NowPlayingInfo` += position_ms/queue_track_ids/queue_index/shuffle/repeat/saved_ms/listen_started_ms (defaults p/ retratos antigos); `persistir_agora` com posição + fila + throttle ~5s; restore aplica posição, não recarimba listen; `persistir_ultima_faixa` some com `settings.last_track`; semente pré-login sai.
Failing tests: `now_playing_roundtrip_preserva_posicao_e_fila` + restore (position_ms=42000 → 42.0s, listen preservado).
Run: focused tests then full suite. Commit: `feat: última reprodução com posição no DB (P22C)`.
Lot: L19-db1 (P22C, ember; DEPOIS do L18).

### Task P22A: settings por conta no DB (bootstrap fica no JSON)
Files: `crates/library/src/db.rs` (mig. 12 `settings`), `lib.rs`, `crates/app/src/settings.rs` (`to_kv_rows/apply_kv_rows`, bootstrap fica), `shell/mod.rs` (`persist_settings` único, import 1x com marca), 0600 no `.sqlite` se `lastfm_key` for ao DB.
Interfaces: tabela própria `settings(key,value)`; campos bootstrap (`prefer_discrete_gpu, locale, ui_scale, window_state`) ficam no JSON; resto vira linha pós-login; `last_track` sai (P22C).
Failing tests: `settings_no_db_sobrevive_reabertura_e_importa_json_uma_vez` + roundtrip settings.
Run: focused tests then full suite. Commit: `feat: settings por conta no DB (P22A)`.
Lot: L20-db2 (P22A, spark; DEPOIS do L19 — db.rs + shell).

### Task P22BD: capas fixas em arquivo + índice no DB, mp4 indexado junto (P22B+P22D)
Files: `crates/library/src/db.rs` (mig. 13 `cover_cache`), `lib.rs`, `cover_cache.rs` (novo, SQL evict), `crates/app/src/still_cover_cache.rs` (novo, espelho cover_cache.rs), `main.rs`, `shell/mod.rs` (`cover_src`), `ui.rs` (canônica), `paths.rs` (`still_cover_cache_dir`), `cover_cache.rs` do app (evicção via SQL p/ mp4).
Interfaces: índice `cover_cache(url_hash,kind,size_px,path,bytes,content_type,accessed_ms,created_ms)`; evicção `ORDER BY accessed_ms` (SQL apaga linhas, app apaga arquivos); orçamento único dividido 1/3 fixa–2/3 mp4 (teto das settings); URL canônica 1280 única; P22D = mp4 com `kind='video'` no mesmo índice.
Failing tests: `capa_fixa_obtem_do_disco_sem_rede_e_evicta_por_acesso`, `cover_cache_index_survives_reopen_and_evicts_oldest`, `eviccao_mp4_respeita_orcamento_video_sem_tocar_fixas`.
Run: focused tests then full suite. Commit: `feat: capas em arquivo + índice no DB (P22BD)`.
Lot: L21-db3 (P22BD, spark; DEPOIS do L20 — db.rs + shell).

### Task P21b: ícone simplificado da bandeja em SVG light + dark
Contexto: a bandeja exige logo simplificado em duas versões — clara (bandeja escura) e escura
(bandeja clara). Base: `crates/app/assets/icons/simbolo.svg` (simplificar se preciso: sem detalhes
finos, legível em 16–22px).
Files: `crates/app/assets/icons/{tray-light.svg,tray-dark.svg}` (novos, nomes a confirmar no lote),
`crates/app/src/tray.rs` (escolhe por tema: `NativeSnapshot.dark` do P20 quando houver, senão o
`appearance` do GPUI), + teste.
Interfaces: `fn icone_bandeja(dark: bool) -> Icon` com os dois SVGs embutidos (`rust-embed`, já no
workspace); fallback: se um dos dois faltar, usa o outro (nunca sem ícone).
Failing test: `icone_bandeja_tem_light_e_dark` (ambos os arquivos existem, parseiam como SVG válido
e são diferentes entre si; `icone_bandeja(true) != icone_bandeja(false)`).
Run: focused tests then full suite. Commit: `feat: ícone simplificado light/dark da bandeja (P21b)`.
Lot: L18b-tray-icons (P21b, ember; DEPOIS do L18 — mesmo tray.rs).
