import type { LibraryItem } from './ipc/types';

export type IdAbaColecao = 'artistas' | 'albuns' | 'faixas' | 'playlists';

export const ABAS_COLECAO: readonly IdAbaColecao[] = ['artistas', 'albuns', 'faixas', 'playlists'];

export type ContagensColecao = Record<IdAbaColecao, number | null>;

export interface ContagemFonte {
  tracks: number;
  albums: number;
  artists: number;
  playlists: number;
}

export interface FiltroAba {
  id: IdAbaColecao;
  rotulo: string;
  ativo: boolean;
  contagem: number | null;
}

export function abaDoSlug(slug: string | undefined | null): IdAbaColecao | null {
  return ABAS_COLECAO.find((aba) => aba === slug) ?? null;
}

export function rotaDaAba(id: IdAbaColecao): string {
  return `#/library/${id}`;
}

export function contagensDaColecao(fonte: ContagemFonte | null): ContagensColecao {
  return {
    artistas: fonte?.artists ?? null,
    albuns: fonte?.albums ?? null,
    faixas: fonte?.tracks ?? null,
    playlists: fonte?.playlists ?? null,
  };
}

export function filtrosDasAbas(
  ativa: string,
  contagens: ContagensColecao,
  rotulo: (id: IdAbaColecao) => string,
): FiltroAba[] {
  return ABAS_COLECAO.map((id) => ({
    id,
    rotulo: rotulo(id),
    ativo: id === ativa,
    contagem: contagens[id],
  }));
}

export function subtituloDoAlbum(item: LibraryItem): string | null {
  const ano = /^\d{4}/.exec(item.releaseDate ?? '')?.[0] ?? null;
  const artista = item.subtitle?.trim() || null;
  if (artista && ano) return `${artista} · ${ano}`;
  return artista ?? ano;
}
