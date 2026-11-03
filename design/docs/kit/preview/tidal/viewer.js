const M = {
  shell: { label: 'Shell e navegação', doc: '01-shell-navegacao.md', source: 'src/ui/sidebar.rs:14 · src/ui/topbar.rs:31 · src/ui/mod.rs:96 · src/ui/keys.rs:18', components: ['titlebar 28', 'sidebar cheia 240 (mín 210) ou rail 72', 'flyout da coleção 190×40', 'cabeçalho Todas as playlists 54', 'linhas de playlist 52', 'top bar com setas, busca 280+120, selos, avatar 32'], actions: ['Open(Page::Home)', 'Back', 'Forward', 'ToggleSidebar', 'FocusSearch', 'SetSearchFilter', 'Quit', 'ShowDialog(Shortcuts)'], states: ['deslogado: só login', 'offline: blank ou banner', 'carregando: skeleton', 'erro: error_row com retry'] },
  home: { label: 'Home', doc: '02-home-explore.md', source: 'src/ui/home.rs:16 · src/ui/home_feeds.rs:22 · src/backend.rs:1910', components: ['abas 14/22 com underline 2', 'atalhos 3 colunas, tile 60, arte 44', 'prateleiras com setas e Ver tudo', 'grade compacta 72/56, 3 colunas', 'cartões Featured 400/550'], actions: ['Open(Home/HomeTab)', 'PlayContext', 'ShufflePlay', 'item_menu'], states: ['skeleton', 'error_row', 'pending inline', 'offline blank'] },
  explore: { label: 'Explorar', doc: '02-home-explore.md', source: 'src/ui/explore.rs:21 · src/ui/explore.rs:43 · src/ui/explore.rs:249', components: ['título 27 + vão 24', 'pills 46, vão 20, fundo #323232', 'grade de links 3 colunas, linha 58', 'prateleiras de cartões', 'tabelas de 5 faixas', 'página de dados em grade ou tabela'], actions: ['open(path,title)', 'PlayContext', 'LoadMore em páginas de dados'], states: ['skeleton de pills/prateleira', 'error_row', 'vazio: módulo some'] },
  search: { label: 'Busca', doc: '03-busca.md', source: 'src/ui/search.rs:17 · src/ui/search.rs:229 · src/ui/search.rs:1030 · src/recent_searches.rs:15', components: ['campo na top bar 280+120', 'dropdown com vão 17: recentes 72, cabeçalho 48, sugestões 56, hits 72', 'pills de escopo', 'Você quis dizer', 'Top resultados misturados', 'recentes: até 10 linhas de 72'], actions: ['Search(query)', 'SetSearchFilter', 'Open(Page)', 'PlayContext', 'RememberOpened'], states: ['digitando mantém resultados anteriores', 'loading 6 linhas', 'erro com retry', 'vazio Nenhum resultado', 'offline blank'] },
  library: { label: 'Biblioteca e coleção', doc: '04-biblioteca-colecao.md', source: 'src/ui/library.rs:24 · src/ui/videos.rs:26 · src/ui/save_later.rs:70 · src/ui/purchases.rs:16 · src/ui/uploads.rs:31 · src/ui/downloads.rs:1', components: ['título 27 + HERO_TOP', 'filtro 32 (sem Mixes)', 'grade de cartões 232', 'vídeos 16:9 mín 260', 'Salvar para depois: 6 pills', 'Compras: abas Álbuns/Faixas', 'Baixados: fila 56 capa 40 + coleções + tabela', 'Uploads: grade + pílula Upload'], actions: ['Open(Page)', 'SetPageSort', 'SetSaveLaterTab', 'PlayContext', 'ToggleSaved*', 'DownloadOffline/RemoveOffline', 'Upload', 'LoadMore'], states: ['Loadable 4 estados', 'skeleton', 'error_row', 'empty_state por aba', 'offline blank/banner'] },
  detail: { label: 'Detalhe', doc: '05-detalhe.md', source: 'src/ui/collection.rs:66 · src/ui/artist.rs:23 · src/ui/radio.rs:22 · src/ui/profile.rs:20 · src/ui/menus.rs:1002', components: ['hero capa 240, título 32→18', 'ações Play/Shuffle + Adicionar/Créditos/Compartilhar/Mais/Baixar', 'tabela header 36', 'artista: Top faixas 5×54, discografia, vídeos, créditos, bio em diálogo', 'rádio: baseada em seed', 'perfil: foto 240/160 + contagens'], actions: ['PlayContext/PlayFromRow', 'ShufflePlay', 'ToggleSaved', 'SaveRadio', 'InviteCollaborator', 'ShowAlbumCredits', 'ShowDialog(ArtistBio)'], states: ['loading_preview + skeleton', 'error_row', 'offline_blank', 'bloqueado: cinza sem play'] },
  player: { label: 'Player, fila e Tocando agora', doc: '06-player-fila-nowplaying.md', source: 'src/ui/player_bar.rs · src/ui/queue.rs:599 · src/ui/now_playing.rs:125 · src/ui/lyrics.rs:91 · src/ui/compact.rs:1', components: ['player bar 88 em 3 zonas', 'transporte 32/40, seek 120–704', 'volume 32×98', 'pill de qualidade', 'fila flutuante 334 (kit: 360)', 'takeover com capa 572 + abas', 'compacto 320×320'], actions: ['ToggleNowPlaying', 'Seek', 'SetVolume', 'ClearQueue', 'SaveQueueAsPlaylist', 'SetNowPlayingTab'], states: ['sem faixa: controles esmaecidos', 'loading no play', 'letras offline/erro/skeleton 8 linhas'] },
  eq: { label: 'Equalizador', doc: '07-eq-visualizer-overlay.md', source: 'src/ui/equalizer.rs:93 · src/eq.rs:39', components: ['gráfico 760×190, eixo log 20–20000 Hz', '10 bandas gráficas ±12 dB', 'paramétrico até 20 bandas, ±24 dB, Q 0,1–24', 'preamp, crossfeed, predefinições', 'import/export Equalizer APO, AutoEQ'], actions: ['ToggleEq', 'SetEqBand/SetEqBands', 'ExportEq'], states: ['bypass com bit-perfect'] },
  menus: { label: 'Menus, diálogos e toasts', doc: '08-menus-dialogs-toasts.md', source: 'src/ui/menus.rs:1002 · src/ui/dialogs.rs:10 · src/ui/mod.rs:1256', components: ['menu 280 com cabeçalho capa 38', 'diálogos: criar, apagar, duplicadas, atalhos, novidades, bio, bloqueados, embed, upload', 'toasts: info 5,5 s, erro 8 s, contador ×n', 'banner offline'], actions: ['ShowDialog/CloseDialog', 'AddToPlaylist', 'RemoveFromPlaylist', 'SetOfflineMode'], states: ['destrutivo: pílula perigo', 'toast acima do dialog'] },
  settings: { label: 'Configurações', doc: '09-settings.md', source: 'src/ui/settings.rs:402–2004', components: ['abas Geral, Reprodução, Downloads, Conta, Sobre', 'coluna 816 centralizada', 'filtro global', 'switch, segmentado, combo, slider, radio'], actions: ['SetTheme', 'RestartEngine', 'ToggleEq', 'SignOut', 'CheckForUpdates'], states: ['dirty exige Aplicar na reprodução'] },
  states: { label: 'Estados', doc: '04-biblioteca-colecao.md · 08-menus-dialogs-toasts.md', source: 'src/ui/mod.rs:689 · src/ui/downloads.rs:34', components: ['skeleton com a mesma grade', 'error_row cartão 480', 'offline_blank', 'login'], actions: ['Retry', 'SetOfflineMode'], states: ['nunca spinner infinito'] }
};

const GROUPS = [['shell', 'Shell'], ['home', 'Home'], ['explore', 'Explorar'], ['search', 'Busca'], ['library', 'Biblioteca'], ['detail', 'Detalhe'], ['player', 'Player'], ['eq', 'Equalizador'], ['menus', 'Menus e diálogos'], ['settings', 'Configurações'], ['states', 'Estados']];
const S = [];
const add = (id, group, title, render) => S.push({ id, group, title, render });
const dimHome = o => shell({ nav: 'home', ...o }, homeForYou());

add('shell-full', 'shell', 'Sidebar cheia', () => shell({ nav: 'home', pl: 1 }, homeForYou()));
add('shell-rail', 'shell', 'Rail colapsado (72)', () => shell({ nav: 'home', rail: 'mini', pl: 1 }, homeForYou()));
add('shell-flyout', 'shell', 'Flyout da coleção', () => shell({ nav: 'collection' }, libPlaylists(), collFlyout()));
add('shell-collection', 'shell', 'Coleção na sidebar', () => shell({ nav: 'collection', colRows: 1, colSel: 1 }, libPlaylists()));
add('shell-account', 'shell', 'Menu da conta', () => shell({ nav: 'home' }, homeForYou(), accountMenu()));
add('shell-offline', 'shell', 'Banner offline', () => shell({ nav: 'home', banner: `<div class="banner">${ic('wifioff', 18)}<span><b>Modo offline ativo.</b> Só faixas baixadas tocam até reconectar.</span><span class="btn">Desativar</span></div>` }, offlinePage()));
add('home-foryou', 'home', 'Para você', () => shell({ nav: 'home', activity: 1 }, homeForYou()));
add('home-staff', 'home', 'Seleções dos Editores', () => shell({ nav: 'home' }, homeStaff()));
add('home-uploads', 'home', 'Uploads', () => shell({ nav: 'home' }, homeUploads()));
add('explore', 'explore', 'Explorar', () => shell({ nav: 'explore' }, explore()));
add('explore-genre', 'explore', 'Módulo: gênero', () => shell({ nav: 'explore' }, exploreGenre()));
add('explore-data', 'explore', 'Página de dados', () => shell({ nav: 'explore' }, exploreData()));
add('search-recent', 'search', 'Buscas recentes', () => shell({ nav: 'home', search: { q: '' } }, recents()));
add('search-dropdown', 'search', 'Dropdown ao digitar', () => shell({ nav: 'home', search: { q: 'luna ma' } }, recents(), dropdown()));
add('search-top', 'search', 'Top resultados', () => shell({ nav: 'home', search: { q: 'luna marés' } }, searchTop()));
add('search-songs', 'search', 'Filtro: Músicas', () => shell({ nav: 'home', search: { q: 'luna marés' } }, searchSongs()));
add('search-albums', 'search', 'Filtro: Álbuns', () => shell({ nav: 'home', search: { q: 'luna marés' } }, searchAlbums()));
add('search-videos', 'search', 'Filtro: Vídeos', () => shell({ nav: 'home', search: { q: 'luna marés' } }, searchVideos()));
add('search-none', 'search', 'Sem resultados', () => shell({ nav: 'home', search: { q: 'xqzvw' } }, searchNone()));
add('search-loading', 'search', 'Carregando', () => shell({ nav: 'home', search: { q: 'luna marés' } }, searchLoad()));
add('search-error', 'search', 'Erro', () => shell({ nav: 'home', search: { q: 'luna marés' } }, searchErr()));
add('lib-mixes', 'library', 'Mixes e rádio', () => shell({ nav: 'collection' }, libMixes()));
add('lib-playlists', 'library', 'Playlists', () => shell({ nav: 'collection' }, libPlaylists()));
add('lib-albums', 'library', 'Álbuns', () => shell({ nav: 'collection' }, libAlbums()));
add('lib-tracks', 'library', 'Faixas (curtidas)', () => shell({ nav: 'collection', pl: 0 }, `<div class="tint" style="--h:190"><div class="col" style="gap:0">${heroBlock('Playlist', 'Músicas Curtidas', '<b>Gus Munix</b>', '248 FAIXAS (14:02:11)', 190)}${actions([['dl', 'Baixar']])}<div style="margin-bottom:12px">${filter('Filtrar faixas')}</div>${table(tracks(10, { off: 2 }), { play: 1 })}</div></div>`));
add('lib-videos', 'library', 'Vídeos', () => shell({ nav: 'collection' }, libVideos()));
add('lib-profiles', 'library', 'Perfis', () => shell({ nav: 'collection' }, libProfiles()));
add('lib-purchases', 'library', 'Compras', () => shell({ nav: 'collection' }, libPurchases()));
add('lib-save', 'library', 'Salvar para depois', () => shell({ nav: 'collection' }, libSave()));
add('lib-downloaded', 'library', 'Baixados', () => shell({ nav: 'collection' }, libDownloaded()));
add('lib-uploads', 'library', 'Uploads', () => shell({ nav: 'upload' }, libUploads()));
add('lib-empty', 'library', 'Vazio', () => shell({ nav: 'collection' }, libEmpty()));
add('detail-playlist', 'detail', 'Playlist', () => shell({ nav: 'collection', pl: 4 }, detailPlaylist()));
add('detail-album', 'detail', 'Álbum', () => shell({ nav: 'home', pl: 2 }, detailAlbum()));
add('detail-credits', 'detail', 'Créditos do álbum', () => shell({ nav: 'home' }, detailCredits()));
add('detail-artist', 'detail', 'Artista', () => shell({ nav: 'home' }, detailArtist()));
add('detail-bio', 'detail', 'Biografia do artista', () => shell({ nav: 'home' }, detailArtist(), dlgBio()));
add('detail-mix', 'detail', 'Mix', () => shell({ nav: 'home', pl: 1 }, detailMix()));
add('detail-radio', 'detail', 'Rádio', () => shell({ nav: 'home', pl: 7 }, detailRadio()));
add('detail-profile', 'detail', 'Perfil', () => shell({ nav: 'home' }, detailProfile()));
add('detail-blocked', 'detail', 'Conteúdo bloqueado', () => shell({ nav: 'home' }, blocked()));
add('player-bar', 'player', 'Player bar', () => shell({ nav: 'home', liked: 1, shuf: 1, lyrics: 0 }, homeForYou()));
add('player-volume', 'player', 'Volume', () => shell({ nav: 'home' }, homeForYou(), volPop()));
add('player-output', 'player', 'Saída de áudio', () => shell({ nav: 'home', dev: 1 }, homeForYou(), outPop()));
add('player-queue', 'player', 'Fila (painel)', () => shell({ nav: 'home', queue: 1 }, homeForYou(), queuePanel()));
add('player-queuepage', 'player', 'Fila (página)', () => shell({ nav: 'home', queue: 1 }, queuePage()));
add('np-lyrics', 'player', 'Tocando agora: letras', () => shell({ nav: 'home', tp: 1, lyrics: 1 }, '', npBase(lyrics())));
add('np-credits', 'player', 'Tocando agora: créditos', () => shell({ nav: 'home', tp: 1 }, '', npBase(credits())));
add('np-similar', 'player', 'Tocando agora: semelhantes', () => shell({ nav: 'home', tp: 1 }, '', npBase(similar())));
add('np-cover', 'player', 'Tocando agora: só capa', () => shell({ nav: 'home', tp: 1 }, '', npBase('', 190, 1)));
add('np-empty', 'player', 'Nada tocando', () => shell({ nav: 'home', empty: 1 }, '', npEmpty()));
add('player-compact', 'player', 'Modo compacto', () => compactWin(false));
add('player-compact-lyrics', 'player', 'Compacto com letras', () => compactWin(true));
add('eq-graphic', 'eq', 'Gráfico', () => shell({ nav: 'home' }, eqPage(false)));
add('eq-param', 'eq', 'Paramétrico', () => shell({ nav: 'home' }, eqPage(true)));
add('menu-track', 'menus', 'Menu de faixa', () => shell({ nav: 'collection', pl: 4 }, detailPlaylist(), trackMenu(420, 330, 1) + addPlMenu(708, 372)));
add('menu-share', 'menus', 'Submenu Compartilhar', () => shell({ nav: 'collection', pl: 4 }, detailPlaylist(), trackMenu(420, 330) + shareMenu(708, 500)));
add('menu-all', 'menus', 'Menus por entidade', () => shell({ nav: 'home' }, menusGallery()));
add('dlg-create', 'menus', 'Criar playlist', () => shell({ nav: 'home' }, homeForYou(), dlgCreate()));
add('dlg-delete', 'menus', 'Apagar playlist', () => shell({ nav: 'home' }, homeForYou(), dlgDelete()));
add('dlg-dup', 'menus', 'Faixas duplicadas', () => shell({ nav: 'home' }, homeForYou(), dlgDup()));
add('dlg-shortcuts', 'menus', 'Atalhos de teclado', () => shell({ nav: 'home' }, homeForYou(), dlgShortcuts()));
add('dlg-whats', 'menus', 'Novidades', () => shell({ nav: 'home' }, homeForYou(), dlgWhats()));
add('dlg-blocked', 'menus', 'Bloqueados', () => shell({ nav: 'home' }, homeForYou(), dlgBlocked()));
add('dlg-embed', 'menus', 'Código de incorporação', () => shell({ nav: 'home' }, homeForYou(), dlgEmbed()));
add('dlg-upload', 'menus', 'Organizar uploads', () => shell({ nav: 'upload' }, libUploads(), dlgOrganize()));
add('toasts', 'menus', 'Toasts', () => shell({ nav: 'home' }, homeForYou(), toasts()));
add('set-general', 'settings', 'Geral', () => shell({ nav: 'home' }, setGeneral()));
add('set-playback', 'settings', 'Reprodução', () => shell({ nav: 'home' }, setPlayback()));
add('set-downloads', 'settings', 'Downloads', () => shell({ nav: 'home' }, setDownloads()));
add('set-account', 'settings', 'Conta', () => shell({ nav: 'home' }, setAccount()));
add('set-about', 'settings', 'Sobre', () => shell({ nav: 'home' }, setAbout()));
add('state-login', 'states', 'Deslogado', loginScreen);
add('state-loading', 'states', 'Carregando', () => shell({ nav: 'home' }, loadingHome()));
add('state-error', 'states', 'Erro de página', () => shell({ nav: 'home' }, errorPage()));
add('state-offline', 'states', 'Offline sem dados', () => shell({ nav: 'home' }, offlinePage()));

const $ = id => document.getElementById(id);
let cur = 0;
const fitFrame = () => {
  const fit = $('fit');
  const stage = $('stage').firstElementChild;
  const avail = $('scroller').clientWidth - 48;
  const k = Math.min(1, avail / 1280);
  fit.style.width = 1280 * k + 'px';
  fit.style.height = 800 * k + 'px';
  if (stage) stage.style.transform = `scale(${k})`;
};
const metaBlock = (t, arr) => `<section><h3>${t}</h3><ul>${arr.map(x => `<li><code>${x}</code></li>`).join('')}</ul></section>`;
const show = i => {
  cur = (i + S.length) % S.length;
  const s = S[cur];
  const g = M[s.group];
  $('stage').innerHTML = s.render();
  $('grp').textContent = g.label;
  $('ttl').textContent = s.title;
  $('meta').innerHTML = `<section><h3>Fonte no estudo</h3><li><code>${g.doc}</code></li><li><code>${g.source}</code></li></section>${metaBlock('Componentes', g.components)}${metaBlock('Ações', g.actions)}${metaBlock('Estados', g.states)}`;
  document.querySelectorAll('.nav a').forEach(a => a.classList.toggle('on', a.dataset.id === s.id));
  document.querySelector('.nav a.on')?.scrollIntoView({ block: 'nearest' });
  history.replaceState(null, '', '#' + s.id);
  fitFrame();
};
const buildNav = () => {
  $('nav').innerHTML = `<h1>Telas TIDAL</h1><p class="lead">Representação de ${S.length} telas e estados do estudo, desenhadas com os tokens do Talune. Sem assets, marca ou texto de terceiros.</p>` + GROUPS.map(([k, label]) => `<h2>${label}</h2>` + S.filter(s => s.group === k).map(s => `<a tabindex="0" data-id="${s.id}">${s.title}<span class="n">${S.indexOf(s) + 1}</span></a>`).join('')).join('');
  $('nav').addEventListener('click', e => { const a = e.target.closest('a'); if (a) show(S.findIndex(s => s.id === a.dataset.id)); });
  $('nav').addEventListener('keydown', e => { if (e.key === 'Enter') e.target.click(); });
};
document.addEventListener('click', e => {
  const t = e.target.closest('[data-go]');
  if (t && t.dataset.go) show(S.findIndex(s => s.id === t.dataset.go));
});
$('prev').onclick = () => show(cur - 1);
$('next').onclick = () => show(cur + 1);
document.addEventListener('keydown', e => {
  if (e.key === 'ArrowLeft' && e.altKey) show(cur - 1);
  if (e.key === 'ArrowRight' && e.altKey) show(cur + 1);
});
window.addEventListener('resize', fitFrame);
buildNav();
const start = S.findIndex(s => s.id === location.hash.slice(1));
show(start < 0 ? 0 : start);
