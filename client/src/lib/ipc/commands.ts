import { invoke as invokeTauri } from '@tauri-apps/api/core';
import { emit, listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  AuthChallenge,
  AuthCompleteParams,
  AuthEmbutidoParams,
  AuthLoginParams,
  AuthStatus,
  CacheLimparResultado,
  CachePodarResultado,
  CacheTamanho,
  CatalogAlbumCredits,
  CatalogAlbumReview,
  CatalogArtistBio,
  CatalogDetailPage,
  CatalogExploreParams,
  CatalogHomePage,
  CatalogHomeParams,
  CatalogResults,
  CatalogSuggestion,
  ClientInfo,
  CollectionFeedPage,
  AtividadeArtistas,
  AtividadeMes,
  ContaInfo,
  DownloadsRemoveResult,
  LetraPagina,
  PlaylistResultado,
  UploadsPagina,
  CollectionFeedParams,
  CollectionMixesParams,
  CoverAnimated,
  CrossfadeState,
  DeviceSummary,
  LibraryHistoryPage,
  LibraryHistoryParams,
  LibraryItem,
  LibraryPage,
  LibraryQueryParams,
  LibraryRecentAlbumsPage,
  LibraryRecentAlbumsParams,
  LibraryRecentDay,
  LibrarySaveKind,
  LibrarySaveResult,
  LibraryStats,
  LibrarySync,
  PlaybackQuality,
  QueueChanged,
  QueueScope,
  QueueSource,
  QueueStatus,
  QueueView,
  ScrobbleChallenge,
  ScrobbleEnabled,
  ScrobbleStatus,
  ExplicitAllow,
  JanelaFecharOculta,
  SearchScope,
  TrackRef,
  UpdaterAutomatico,
  UpdaterEstado,
  VideoResultado,
} from './types';
import {
  LIBRARY_HISTORY_CHANGED_EVENT,
  LIBRARY_RECENTS_CHANGED_EVENT,
  LINK_EVENT,
  QUEUE_CHANGED_EVENT,
  QUEUE_STATUS_EVENT,
  READY_EVENT,
  UPDATER_STATUS_EVENT,
} from './types';
import {
  COMANDO_RASTRO,
  rastroAtivo,
  registrarComando,
  type DetalheRastro,
  type TipoRastro,
} from './rastro';

async function invoke<T>(...chamada: Parameters<typeof invokeTauri>): Promise<T> {
  if (!rastroAtivo()) return invokeTauri<T>(...chamada);
  const inicio = performance.now();
  try {
    const resposta = await invokeTauri<T>(...chamada);
    registrarComando(chamada[0], performance.now() - inicio, null);
    return resposta;
  } catch (erro) {
    registrarComando(chamada[0], performance.now() - inicio, erro);
    throw erro;
  }
}

export function traceUi(kind: TipoRastro, detail: DetalheRastro): Promise<void> {
  return invokeTauri<void>(COMANDO_RASTRO, { kind, detail });
}

export function clientInfo(): Promise<ClientInfo> {
  return invoke<ClientInfo>('client_info');
}

export function authStatus(): Promise<AuthStatus> {
  return invoke<AuthStatus>('auth_status');
}

export function authLogin(params?: AuthLoginParams): Promise<AuthChallenge> {
  return invoke<AuthChallenge>('auth_login', { flow: params?.flow ?? null });
}

export function authComplete(params: AuthCompleteParams): Promise<AuthStatus> {
  return invoke<AuthStatus>('auth_complete', {
    loginId: params.loginId,
    callbackUrl: params.callbackUrl,
  });
}

export function authCompleteColado(loginId: string): Promise<AuthStatus> {
  return invoke<AuthStatus>('auth_complete_colado', { loginId });
}

export function authAutorizarEmbutido(params: AuthEmbutidoParams): Promise<AuthStatus> {
  return invoke<AuthStatus>('auth_autorizar_embutido', {
    loginId: params.loginId,
    verificationUri: params.verificationUri,
    expiresIn: params.expiresIn,
  });
}

export function authAbrirNavegador(params: { verificationUri: string }): Promise<void> {
  return invoke<void>('auth_abrir_navegador', {
    verificationUri: params.verificationUri,
  });
}

export function authCancelarEmbutido(): Promise<void> {
  return invoke<void>('auth_cancelar_embutido');
}

export function authLogout(): Promise<AuthStatus> {
  return invoke<AuthStatus>('auth_logout');
}

export function catalogSearch(query: string, scope?: SearchScope): Promise<CatalogResults> {
  return invoke<CatalogResults>('catalog_search', { query, scope: scope ?? null });
}

export function catalogSuggest(query: string, limit?: number): Promise<CatalogSuggestion[]> {
  return invoke<CatalogSuggestion[]>('catalog_suggest', { query, limit: limit ?? null });
}

export function downloadsList(): Promise<LibraryPage> {
  return invoke<LibraryPage>('downloads_list');
}

export function downloadsRemove(trackId: number): Promise<DownloadsRemoveResult> {
  return invoke<DownloadsRemoveResult>('downloads_remove', { trackId });
}

export function cacheTamanho(): Promise<CacheTamanho> {
  return invoke<CacheTamanho>('cache_tamanho');
}

export function libraryQuery(params: LibraryQueryParams): Promise<LibraryPage> {
  return invoke<LibraryPage>('library_query', {
    kind: params.kind,
    limit: params.limit ?? null,
    offset: params.offset ?? 0,
    sort: params.sort ?? null,
  });
}

export function libraryHistory(params?: LibraryHistoryParams): Promise<LibraryHistoryPage> {
  return invoke<LibraryHistoryPage>('library_history', {
    limit: params?.limit ?? null,
    cursor: params?.cursor ?? null,
  });
}

export function libraryRecentAlbums(
  params?: LibraryRecentAlbumsParams,
): Promise<LibraryRecentAlbumsPage> {
  return invoke<LibraryRecentAlbumsPage>('library_recent_albums', {
    limit: params?.limit ?? null,
    offset: params?.offset ?? 0,
  });
}

export function libraryPlaylists(): Promise<LibraryItem[]> {
  return libraryQuery({ kind: 'playlists', limit: 100, offset: 0, sort: 'added' }).then(
    (pagina) => pagina.items,
  );
}

export function libraryRecents(dayLimit = 1, entryLimit = 10): Promise<LibraryRecentDay[]> {
  return invoke<LibraryRecentDay[]>('library_recents', { dayLimit, entryLimit });
}

export function libraryStats(): Promise<LibraryStats> {
  return invoke<LibraryStats>('library_stats');
}

export function librarySync(mode = 'full'): Promise<LibrarySync> {
  return invoke<LibrarySync>('library_sync', { mode });
}

export function librarySave(kind: LibrarySaveKind, id: string): Promise<LibrarySaveResult> {
  return invoke<LibrarySaveResult>('library_save', { kind, id });
}

export function libraryRemove(kind: LibrarySaveKind, id: string): Promise<LibrarySaveResult> {
  return invoke<LibrarySaveResult>('library_remove', { kind, id });
}

export function catalogHome(params?: CatalogHomeParams): Promise<CatalogHomePage> {
  return invoke<CatalogHomePage>('catalog_home', {
    feed: params?.feed ?? null,
    limit: params?.limit ?? null,
    country: params?.country ?? null,
    locale: params?.locale ?? null,
  });
}

export function catalogExplore(params?: CatalogExploreParams): Promise<CatalogHomePage> {
  return invoke<CatalogHomePage>('catalog_explore', {
    limit: params?.limit ?? null,
    country: params?.country ?? null,
    locale: params?.locale ?? null,
  });
}

export function catalogAlbum(id: string): Promise<CatalogDetailPage> {
  return invoke<CatalogDetailPage>('catalog_album', { id });
}

export function catalogArtist(id: string, limit?: number): Promise<CatalogDetailPage> {
  return invoke<CatalogDetailPage>('catalog_artist', { id, limit: limit ?? null });
}

export function catalogPlaylist(id: string): Promise<CatalogDetailPage> {
  return invoke<CatalogDetailPage>('catalog_playlist', { id });
}

export function catalogMore(cursor: string, limit?: number): Promise<CatalogDetailPage> {
  return invoke<CatalogDetailPage>('catalog_more', { cursor, limit: limit ?? null });
}

export function catalogAlbumCredits(id: string): Promise<CatalogAlbumCredits> {
  return invoke<CatalogAlbumCredits>('catalog_album_credits', { id });
}

export function cacheLimpar(): Promise<CacheLimparResultado> {
  return invoke<CacheLimparResultado>('cache_limpar');
}

export function cachePodar(): Promise<CachePodarResultado> {
  return invoke<CachePodarResultado>('cache_podar');
}

export function catalogAlbumReview(albumId: string): Promise<CatalogAlbumReview | null> {
  return invoke<CatalogAlbumReview | null>('catalog_album_review', { albumId });
}

export function catalogArtistBio(artistId: string): Promise<CatalogArtistBio | null> {
  return invoke<CatalogArtistBio | null>('catalog_artist_bio', { artistId });
}

export function videoGet(videoId: string): Promise<VideoResultado> {
  return invoke<VideoResultado>('video_get', { videoId });
}

export function collectionMixes(params?: CollectionMixesParams): Promise<CatalogDetailPage> {
  return invoke<CatalogDetailPage>('collection_mixes', {
    limit: params?.limit ?? null,
    cursor: params?.cursor ?? null,
  });
}

export function collectionFeed(params?: CollectionFeedParams): Promise<CollectionFeedPage> {
  return invoke<CollectionFeedPage>('collection_feed', {
    limit: params?.limit ?? null,
  });
}

export function contaGet(): Promise<ContaInfo> {
  return invoke<ContaInfo>('conta_get');
}

export function letraGet(trackId: number): Promise<LetraPagina> {
  return invoke<LetraPagina>('letra_get', { trackId });
}

export function playlistCreate(name: string, description?: string): Promise<PlaylistResultado> {
  return invoke<PlaylistResultado>('playlist_create', { name, description: description ?? null });
}

export function playlistUpdate(
  playlistId: string,
  etag: string,
  name?: string,
  description?: string,
): Promise<PlaylistResultado> {
  return invoke<PlaylistResultado>('playlist_update', {
    playlistId,
    etag,
    name: name ?? null,
    description: description ?? null,
  });
}

export function playlistDelete(playlistId: string, etag: string): Promise<boolean> {
  return invoke<boolean>('playlist_delete', { playlistId, etag });
}

export function playlistAdd(playlistId: string, etag: string, trackIds: number[]): Promise<PlaylistResultado> {
  return invoke<PlaylistResultado>('playlist_add', { playlistId, etag, trackIds });
}

export function playlistRemove(playlistId: string, etag: string, trackIds: number[]): Promise<PlaylistResultado> {
  return invoke<PlaylistResultado>('playlist_remove', { playlistId, etag, trackIds });
}

export function uploadsList(cursor?: string): Promise<UploadsPagina> {
  return invoke<UploadsPagina>('uploads_list', { cursor: cursor ?? null });
}

export function uploadsDeleteRelease(id: string): Promise<boolean> {
  return invoke<boolean>('uploads_delete_release', { id });
}

export function activityTimeline(): Promise<AtividadeMes[]> {
  return invoke<AtividadeMes[]>('activity_timeline');
}

export function activityTopArtists(period: string): Promise<AtividadeArtistas> {
  return invoke<AtividadeArtistas>('activity_top_artists', { period });
}

export function coverAnimatedGet(): Promise<CoverAnimated> {
  return invoke<CoverAnimated>('cover_animated_get');
}

export function coverAnimatedSet(animated: boolean): Promise<CoverAnimated> {
  return invoke<CoverAnimated>('cover_animated_set', { animated });
}

export function scrobbleStatus(): Promise<ScrobbleStatus> {
  return invoke<ScrobbleStatus>('scrobble_status');
}

export function scrobbleLogin(): Promise<ScrobbleChallenge> {
  return invoke<ScrobbleChallenge>('scrobble_login');
}

export function scrobbleComplete(loginId: string): Promise<ScrobbleStatus> {
  return invoke<ScrobbleStatus>('scrobble_complete', { loginId });
}

export function scrobbleLogout(): Promise<ScrobbleStatus> {
  return invoke<ScrobbleStatus>('scrobble_logout');
}

export function scrobbleEnabledGet(): Promise<ScrobbleEnabled> {
  return invoke<ScrobbleEnabled>('scrobble_enabled_get');
}

export function scrobbleEnabledSet(enabled: boolean): Promise<ScrobbleEnabled> {
  return invoke<ScrobbleEnabled>('scrobble_enabled_set', { enabled });
}

export function explicitAllowGet(): Promise<ExplicitAllow> {
  return invoke<ExplicitAllow>('explicit_allow_get');
}

export function explicitAllowSet(allowed: boolean): Promise<ExplicitAllow> {
  return invoke<ExplicitAllow>('explicit_allow_set', { allowed });
}

export function janelaFecharOcultaSet(oculta: boolean): Promise<JanelaFecharOculta> {
  return invoke<JanelaFecharOculta>('janela_fechar_oculta_set', { oculta });
}

export function janelaFecharOcultaGet(): Promise<JanelaFecharOculta> {
  return invoke<JanelaFecharOculta>('janela_fechar_oculta_get');
}

export function updaterEstado(): Promise<UpdaterEstado> {
  return invoke<UpdaterEstado>('updater_estado');
}

export function updaterVerificar(): Promise<UpdaterEstado> {
  return invoke<UpdaterEstado>('updater_verificar');
}

export function updaterBaixarInstalar(): Promise<UpdaterEstado> {
  return invoke<UpdaterEstado>('updater_baixar_instalar');
}

export function updaterInstalar(): Promise<UpdaterEstado> {
  return invoke<UpdaterEstado>('updater_instalar');
}

export function updaterReiniciar(): Promise<void> {
  return invoke<void>('updater_reiniciar');
}

export function updaterAdiar(): Promise<UpdaterEstado> {
  return invoke<UpdaterEstado>('updater_adiar');
}

export function updaterAutoGet(): Promise<UpdaterAutomatico> {
  return invoke<UpdaterAutomatico>('updater_auto_get');
}

export function updaterAutoSet(automatico: boolean): Promise<UpdaterAutomatico> {
  return invoke<UpdaterAutomatico>('updater_auto_set', { automatico });
}

export function onUpdaterStatus(handler: (estado: UpdaterEstado) => void): Promise<UnlistenFn> {
  return listen<UpdaterEstado>(UPDATER_STATUS_EVENT, (event) => handler(event.payload));
}

export function queueStatus(): Promise<QueueStatus> {
  return invoke<QueueStatus>('queue_status');
}

export function queuePlay(
  trackId?: string,
  source?: QueueSource | null,
): Promise<QueueStatus> {
  return invoke<QueueStatus>('queue_play', {
    trackId: trackId ?? null,
    source: source ?? null,
  });
}

export function queuePlayList(
  trackIds: string[],
  index: number,
  source?: QueueSource | null,
): Promise<QueueStatus> {
  return invoke<QueueStatus>('queue_play_list', {
    trackIds,
    index,
    source: source ?? null,
  });
}

export function queuePlayShuffled(
  trackIds: string[],
  source?: QueueSource | null,
): Promise<QueueStatus> {
  return invoke<QueueStatus>('queue_play_shuffled', {
    trackIds,
    source: source ?? null,
  });
}

export function queuePause(): Promise<QueueStatus> {
  return invoke<QueueStatus>('queue_pause');
}

export function queueNext(): Promise<QueueStatus> {
  return invoke<QueueStatus>('queue_next');
}

export function onQueueStatus(handler: (status: QueueStatus) => void): Promise<UnlistenFn> {
  return listen<QueueStatus>(QUEUE_STATUS_EVENT, (event) => handler(event.payload));
}

export function onQueueChanged(handler: (changed: QueueChanged) => void): Promise<UnlistenFn> {
  return listen<QueueChanged>(QUEUE_CHANGED_EVENT, (event) => handler(event.payload));
}

export function onLibraryHistoryChanged(handler: () => void): Promise<UnlistenFn> {
  return listen<Record<string, never>>(LIBRARY_HISTORY_CHANGED_EVENT, () => handler());
}

export function onLibraryRecentsChanged(handler: () => void): Promise<UnlistenFn> {
  return listen<Record<string, never>>(LIBRARY_RECENTS_CHANGED_EVENT, () => handler());
}

export function onLink(handler: (rota: string) => void): Promise<UnlistenFn> {
  return listen<string>(LINK_EVENT, (event) => handler(event.payload));
}

export function avisarPronto(): Promise<void> {
  return emit(READY_EVENT);
}

export function queuePrevious(): Promise<QueueStatus> {
  return invoke<QueueStatus>('queue_previous');
}

export function queueStop(): Promise<QueueStatus> {
  return invoke<QueueStatus>('queue_stop');
}

export function playerSeek(seconds: number): Promise<QueueStatus> {
  return invoke<QueueStatus>('player_seek', { seconds });
}

export function playerVolume(volume: number, force: boolean): Promise<QueueStatus> {
  return invoke<QueueStatus>('player_volume', { volume, force });
}

export function playerCrossfadeSet(ms: number): Promise<QueueStatus> {
  return invoke<QueueStatus>('player_crossfade_set', { ms });
}

export function playerCrossfadeGet(): Promise<CrossfadeState> {
  return invoke<CrossfadeState>('player_crossfade_get');
}

export function muteSet(muted: boolean): Promise<QueueStatus> {
  return invoke<QueueStatus>('mute_set', { muted });
}

export function queueTrack(trackId: string): Promise<TrackRef> {
  return invoke<TrackRef>('queue_track', { trackId });
}

export function queueShuffle(seed?: number, pivot?: number, scope?: QueueScope | null): Promise<QueueStatus> {
  return invoke<QueueStatus>('queue_shuffle', {
    seed: seed ?? null,
    pivot: pivot ?? null,
    scope: scope ?? null,
  });
}

export function queuePlayScope(scope: QueueScope): Promise<QueueStatus> {
  return invoke<QueueStatus>('queue_play_scope', { scope });
}

export function queueUnshuffle(): Promise<QueueStatus> {
  return invoke<QueueStatus>('queue_unshuffle');
}

export function queueSkipOccurrence(): Promise<QueueStatus> {
  return invoke<QueueStatus>('queue_skip_occurrence');
}

export function queueRestore(): Promise<QueueStatus> {
  return invoke<QueueStatus>('queue_restore');
}

export function queueBlockArtist(artistId: string, artistName?: string | null): Promise<QueueStatus> {
  return invoke<QueueStatus>('queue_block_artist', {
    artistId,
    artistName: artistName ?? null,
  });
}

export function queueUnblockArtist(artistId: string, artistName?: string | null): Promise<QueueStatus> {
  return invoke<QueueStatus>('queue_unblock_artist', {
    artistId,
    artistName: artistName ?? null,
  });
}

export function repeatSet(mode: string): Promise<QueueStatus> {
  return invoke<QueueStatus>('repeat_set', { mode });
}

export function qualitySet(quality: PlaybackQuality): Promise<QueueStatus> {
  return invoke<QueueStatus>('quality_set', { quality });
}

export function exclusiveSet(enabled: boolean): Promise<QueueStatus> {
  return invoke<QueueStatus>('exclusive_set', { enabled });
}

export function devicesList(): Promise<DeviceSummary[]> {
  return invoke<DeviceSummary[]>('devices_list');
}

export function deviceSelect(deviceId: string | null): Promise<QueueStatus> {
  return invoke<QueueStatus>('device_select', { deviceId });
}

export function queueGet(): Promise<QueueView> {
  return invoke<QueueView>('queue_get');
}

export function queueSet(
  trackIds: string[],
  index: number,
  source?: QueueSource | null,
): Promise<QueueStatus> {
  return invoke<QueueStatus>('queue_set', { trackIds, index, source: source ?? null });
}
