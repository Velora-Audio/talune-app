import { invoke } from '@tauri-apps/api/core';
import type { PlaylistResultado } from './types';

export function playlistReorder(
  playlistId: string,
  etag: string,
  trackIds: number[],
): Promise<PlaylistResultado> {
  return invoke<PlaylistResultado>('playlist_reorder', { playlistId, etag, trackIds });
}

export function playlistDefinirCapa(
  playlistId: string,
  etag: string,
  imageBase64: string,
  contentType?: string,
): Promise<PlaylistResultado> {
  return invoke<PlaylistResultado>('playlist_definir_capa', {
    playlistId,
    etag,
    imageBase64,
    contentType: contentType ?? null,
  });
}
