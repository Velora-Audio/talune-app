import { invoke } from '@tauri-apps/api/core';

export interface Pasta {
  id: string;
  name: string;
  playlistIds: string[];
}

export interface PastasPagina {
  folders: Pasta[];
}

export interface PastaCriada {
  folder: Pasta;
}

export interface PastaApagada {
  folderId: string;
  deleted: boolean;
}

export interface PastaMovida {
  playlistId: string;
  folderId: string | null;
}

export function pastasListar(): Promise<PastasPagina> {
  return invoke<PastasPagina>('pastas_listar');
}

export function pastasCriar(name: string): Promise<PastaCriada> {
  return invoke<PastaCriada>('pastas_criar', { name });
}

export function pastasApagar(folderId: string): Promise<PastaApagada> {
  return invoke<PastaApagada>('pastas_apagar', { folderId });
}

export function pastasMover(playlistId: string, folderId: string | null): Promise<PastaMovida> {
  return invoke<PastaMovida>('pastas_mover', { playlistId, folderId });
}
