import { invoke } from '@tauri-apps/api/core';
import { emit, listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  AuthChallenge,
  AuthCompleteParams,
  AuthEmbutidoParams,
  AuthLoginParams,
  AuthStatus,
  CatalogDetailPage,
  CatalogHomePage,
  CatalogHomeParams,
  CatalogResults,
  ClientInfo,
  DeviceSummary,
  LibraryResults,
  QueueStatus,
  QueueView,
  TrackRef,
} from './types';
import { LINK_EVENT, QUEUE_STATUS_EVENT, READY_EVENT } from './types';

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

export function authCancelarEmbutido(): Promise<void> {
  return invoke<void>('auth_cancelar_embutido');
}

export function authLogout(): Promise<AuthStatus> {
  return invoke<AuthStatus>('auth_logout');
}

export function catalogSearch(query: string): Promise<CatalogResults> {
  return invoke<CatalogResults>('catalog_search', { query });
}

export function libraryList(): Promise<LibraryResults> {
  return invoke<LibraryResults>('library_list');
}

export function catalogHome(params?: CatalogHomeParams): Promise<CatalogHomePage> {
  return invoke<CatalogHomePage>('catalog_home', {
    feed: params?.feed ?? null,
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

export function queueStatus(): Promise<QueueStatus> {
  return invoke<QueueStatus>('queue_status');
}

export function queuePlay(trackId?: string): Promise<QueueStatus> {
  return invoke<QueueStatus>('queue_play', { trackId: trackId ?? null });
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

export function queueTrack(trackId: string): Promise<TrackRef> {
  return invoke<TrackRef>('queue_track', { trackId });
}

export function queueShuffle(seed?: number, pivot?: number): Promise<QueueStatus> {
  return invoke<QueueStatus>('queue_shuffle', {
    seed: seed ?? null,
    pivot: pivot ?? null,
  });
}

export function queueUnshuffle(): Promise<QueueStatus> {
  return invoke<QueueStatus>('queue_unshuffle');
}

export function repeatSet(mode: string): Promise<QueueStatus> {
  return invoke<QueueStatus>('repeat_set', { mode });
}

export function qualitySet(quality: string): Promise<QueueStatus> {
  return invoke<QueueStatus>('quality_set', { quality });
}

export function exclusiveSet(enabled: boolean): Promise<QueueStatus> {
  return invoke<QueueStatus>('exclusive_set', { enabled });
}

export function devicesList(): Promise<DeviceSummary[]> {
  return invoke<DeviceSummary[]>('devices_list');
}

export function deviceSelect(deviceId: string): Promise<QueueStatus> {
  return invoke<QueueStatus>('device_select', { deviceId });
}

export function queueGet(): Promise<QueueView> {
  return invoke<QueueView>('queue_get');
}

export function queueSet(trackIds: string[], index: number): Promise<QueueStatus> {
  return invoke<QueueStatus>('queue_set', { trackIds, index });
}
