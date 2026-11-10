import type { ItemTrilho } from '../components/comum/Trilho.svelte';
import type { CatalogItemType } from './ipc/types';

export const ROTA_MIXES = '#/library/mixes';
export const TITULO_PADRAO_VER_TUDO = 'Ver tudo';

const KIND_MIXES = 'mix_list';

interface SecaoComCursor {
  kind: string;
  title: string;
  nextCursor: string | null;
}

interface ItemAbrivel {
  type: string;
  id: string;
  albumId?: string | null;
}

interface ItemListavel {
  type: CatalogItemType;
  id: string;
  title: string;
  subtitle: string | null;
  imageId: string | null;
  qualityTier?: string | null;
  artistId?: string | null;
  albumId?: string | null;
  explicit?: boolean | null;
}

export function itemDaListagem(item: ItemListavel): ItemTrilho {
  return {
    id: item.id,
    titulo: item.title,
    subtitulo: item.subtitle,
    imagemId: item.imageId,
    tipo: item.type,
    tier: item.qualityTier ?? null,
    artistaId: item.artistId ?? null,
    albumId: item.albumId ?? null,
    explicito: item.explicit ?? null,
  };
}

export function mesclarListagem(
  atuais: readonly ItemTrilho[],
  novos: readonly ItemTrilho[],
): ItemTrilho[] {
  const vistos = new Set(atuais.map((item) => item.id));
  return [...atuais, ...novos.filter((item) => !vistos.has(item.id))];
}

export function secaoDoCursor<T extends { nextCursor: string | null }>(
  secoes: readonly T[] | null | undefined,
  cursor: string | null,
): T | null {
  if (!secoes || cursor === null) return null;
  return secoes.find((secao) => secao.nextCursor === cursor) ?? null;
}

export function rotaVerTudo(cursor: string, titulo: string): string {
  return `#/view-all?${new URLSearchParams({ cursor, titulo })}`;
}

export function lerVerTudo(querystring: string | null | undefined): {
  cursor: string | null;
  titulo: string;
} {
  const parametros = new URLSearchParams(querystring ?? '');
  const cursor = parametros.get('cursor');
  const titulo = parametros.get('titulo')?.trim() ?? '';
  return {
    cursor: cursor !== null && cursor.trim().length > 0 ? cursor : null,
    titulo: titulo.length > 0 ? titulo : TITULO_PADRAO_VER_TUDO,
  };
}

export function destinoDaSecaoHome(secao: SecaoComCursor): string | null {
  if (!secao.nextCursor) return null;
  if (secao.kind === KIND_MIXES) return ROTA_MIXES;
  return rotaVerTudo(secao.nextCursor, secao.title);
}

export function destinoDoItem(item: ItemAbrivel): string {
  if (item.type === 'track' && item.albumId) {
    return `#/detail/${item.albumId}?tipo=album&faixa=${item.id}`;
  }
  return `#/detail/${item.id}?tipo=${item.type}`;
}
