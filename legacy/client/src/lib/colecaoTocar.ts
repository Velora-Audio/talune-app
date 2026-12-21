import { rotuloDeTitulo } from './rotulo';
import type { Dicionario } from './i18n/dicionario';
import { t } from './i18n/dicionario';
import { ptBR } from './i18n/pt-BR';
import { engineIndisponivel, mensagemDoErro } from './ipc/falha';
import type {
  CatalogDetailPage,
  LibraryKind,
  LibraryPage,
  LibraryRecentAlbumEntry,
  LibrarySort,
  QueueSource,
} from './ipc/types';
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

export function mensagemFilaVazia(dicio?: Dicionario | null): string {
  return t(dicio ?? ptBR, 'comum.fila-montagem-vazia');
}

export function mensagemDeFila(erro: unknown, dicio?: Dicionario | null): string {
  if (engineIndisponivel(erro)) return t(dicio ?? ptBR, 'falha.engine');
  return mensagemDoErro(erro, t(dicio ?? ptBR, 'comum.fila-montagem-falha'), dicio ?? undefined);
}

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

export function origemDaEntradaRecente(entrada: LibraryRecentAlbumEntry): QueueSource {
  return {
    kind: 'album',
    title: rotuloDeTitulo(entrada.album.id, entrada.album.title),
    itemType: 'album',
    itemId: entrada.album.id,
  };
}

export type DetalheDoAlbum = () => Promise<CatalogDetailPage>;

export function faixasDoDetalhe(pagina: CatalogDetailPage): string[] {
  const secao = pagina.sections.find(
    (atual) => atual.kind === 'tracks' || atual.kind === 'top_tracks',
  );
  if (secao === undefined) return [];
  return secao.items
    .filter((item) => item.type === 'track')
    .map((item) => item.id)
    .filter((id) => id.trim().length > 0);
}

export async function reproduzirEntradaRecente(
  tocador: TocadorDaColecao,
  detalhe: DetalheDoAlbum,
  entrada: LibraryRecentAlbumEntry,
  modo: ModoReproducao,
): Promise<boolean> {
  const ids = entrada.albumSaved
    ? faixasDoDetalhe(await detalhe())
    : (entrada.tracks ?? []).map((faixa) => faixa.id).filter((id) => id.trim().length > 0);
  if (ids.length === 0) return false;
  const origem = origemDaEntradaRecente(entrada);
  if (modo === 'aleatorio') return tocador.tocarEmbaralhado(ids, origem);
  return tocador.tocarLista(ids, 0, origem);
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
