import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  AuthStatus,
  CatalogResults,
  ClientInfo,
  LibraryResults,
  QueueStatus,
} from './types';
import { QUEUE_STATUS_EVENT } from './types';

export function clientInfo(): Promise<ClientInfo> {
  return invoke<ClientInfo>('client_info');
}

export function authStatus(): Promise<AuthStatus> {
  return invoke<AuthStatus>('auth_status');
}

export function catalogSearch(query: string): Promise<CatalogResults> {
  return invoke<CatalogResults>('catalog_search', { query });
}

export function libraryList(): Promise<LibraryResults> {
  return invoke<LibraryResults>('library_list');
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
