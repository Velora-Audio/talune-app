import type { LibraryKind, LibraryPage, LibrarySort, QueueSource } from './ipc/types';
import type { Tocador } from './tocador/Tocador.svelte';

export const ORIGEM_MUSICAS: QueueSource = { kind: 'library', title: 'Músicas' };

export const LIMITE_PAGINA_COLECAO = 50;

export type ModoReproducao = 'ordem' | 'aleatorio';

export type ConsultarPagina = (params: {
  kind: LibraryKind;
  limit: number;
  offset: number;
  sort: LibrarySort;
}) => Promise<LibraryPage>;

type TocadorDaColecao = Pick<Tocador, 'tocarLista' | 'tocarEmbaralhado'>;

export async function reproduzirFaixas(
  tocador: TocadorDaColecao,
  trackIds: readonly string[],
  modo: ModoReproducao,
): Promise<boolean> {
  if (trackIds.length === 0) return false;
  if (modo === 'aleatorio') return tocador.tocarEmbaralhado(trackIds, ORIGEM_MUSICAS);
  return tocador.tocarLista(trackIds, 0, ORIGEM_MUSICAS);
}

export async function listarTodasAsFaixas(
  consultar: ConsultarPagina,
  kind: LibraryKind,
  sort: LibrarySort,
  limite: number = LIMITE_PAGINA_COLECAO,
): Promise<string[]> {
  const ids: string[] = [];
  const vistos = new Set<string>();
  let offset = 0;
  let total = Number.POSITIVE_INFINITY;
  while (offset < total) {
    const pagina = await consultar({ kind, limit: limite, offset, sort });
    total = pagina.total;
    if (pagina.items.length === 0) break;
    for (const item of pagina.items) {
      if (vistos.has(item.id)) continue;
      vistos.add(item.id);
      ids.push(item.id);
    }
    offset += pagina.items.length;
    if (ids.length >= total) break;
  }
  return ids;
}

export async function reproduzirColecaoCompleta(
  tocador: TocadorDaColecao,
  consultar: ConsultarPagina,
  kind: LibraryKind,
  sort: LibrarySort,
  modo: ModoReproducao,
  limite?: number,
): Promise<boolean> {
  const ids =
    limite === undefined
      ? await listarTodasAsFaixas(consultar, kind, sort)
      : await listarTodasAsFaixas(consultar, kind, sort, limite);
  return reproduzirFaixas(tocador, ids, modo);
}
