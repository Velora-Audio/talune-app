import type { CatalogDetailPage, LibraryRecentAlbumEntry } from './ipc/types';
import { catalogAlbum, catalogArtist, catalogPlaylist } from './ipc/commands';
import { faixasDoDetalhe, reproduzirEntradaRecente } from './colecaoTocar';
import { origemDaColecao } from './tocador/origem';
import type { Tocador } from './tocador/Tocador.svelte';

type TocadorDeLista = Pick<Tocador, 'tocarLista' | 'tocarEmbaralhado'>;

export type TipoTocavel = 'album' | 'artist' | 'playlist';

async function detalheDoTipo(tipo: TipoTocavel, id: string): Promise<CatalogDetailPage> {
  if (tipo === 'artist') return catalogArtist(id);
  if (tipo === 'playlist') return catalogPlaylist(id);
  return catalogAlbum(id);
}

export async function tocarItemDeColecao(
  tocador: TocadorDeLista,
  tipo: TipoTocavel,
  id: string,
  titulo: string,
  aoFalhar: () => void,
): Promise<void> {
  try {
    const ids = faixasDoDetalhe(await detalheDoTipo(tipo, id));
    const origem = origemDaColecao(tipo, id, titulo);
    if (ids.length === 0 || origem === null) {
      aoFalhar();
      return;
    }
    if (!(await tocador.tocarLista(ids, 0, origem))) aoFalhar();
  } catch {
    aoFalhar();
  }
}

export async function tocarEntradaDeRecentes(
  tocador: TocadorDeLista,
  entrada: LibraryRecentAlbumEntry,
  aoFalhar: () => void,
): Promise<void> {
  try {
    const ok = await reproduzirEntradaRecente(tocador, () => catalogAlbum(entrada.album.id), entrada, 'ordem');
    if (!ok) aoFalhar();
  } catch {
    aoFalhar();
  }
}
