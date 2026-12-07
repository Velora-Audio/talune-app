import { invoke } from '@tauri-apps/api/core';

export interface ItemSalvarMaisTarde {
  kind: string;
  id: string;
}

export interface SalvarMaisTardePagina {
  items: ItemSalvarMaisTarde[];
  next: string | null;
}

export function salvarMaisTardeListar(cursor?: string): Promise<SalvarMaisTardePagina> {
  return invoke<SalvarMaisTardePagina>('salvar_mais_tarde_listar', { cursor: cursor ?? null });
}

export function salvarMaisTardeDefinir(kind: string, id: string, salvar: boolean): Promise<void> {
  return invoke<void>('salvar_mais_tarde_definir', { kind, id, salvar });
}
