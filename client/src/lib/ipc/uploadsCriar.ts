import { invoke } from '@tauri-apps/api/core';

export interface UploadCriado {
  id: string;
}

export function uploadsCriarRelease(title: string, artistId: string): Promise<UploadCriado> {
  return invoke<UploadCriado>('uploads_criar_release', { title, artistId });
}

export function uploadsCriarFaixa(
  title: string,
  releaseId: string,
  artistId: string,
): Promise<UploadCriado> {
  return invoke<UploadCriado>('uploads_criar_faixa', { title, releaseId, artistId });
}
