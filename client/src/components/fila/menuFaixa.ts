import type { EntradaFila, ItemFila } from '../../lib/fila/filaPainel.svelte';
import type { Dicionario } from '../../lib/i18n/dicionario';
import { t } from '../../lib/i18n/dicionario';
import type { EntradaMenu, ItemMenu } from '../comum/MenuContexto.svelte';

export type IdAcaoFaixa =
  | 'tocar'
  | 'mover-cima'
  | 'mover-baixo'
  | 'remover'
  | 'abrir-album'
  | 'abrir-artista';

export interface PosicaoNaFila {
  indiceAtual: number;
  total: number;
}

export function rotaDoAlbum(item: ItemFila): string | null {
  if (item.albumId === null) return null;
  return `/detail/${encodeURIComponent(item.albumId)}?tipo=album&faixa=${encodeURIComponent(item.id)}`;
}

export function rotaDoArtista(item: ItemFila): string | null {
  if (item.artistaId === null) return null;
  return `/detail/${encodeURIComponent(item.artistaId)}?tipo=artist`;
}

function acao(id: IdAcaoFaixa, rotulo: string, icone?: ItemMenu['icone']): ItemMenu {
  return { tipo: 'item', id, rotulo, icone: icone ?? null };
}

export function entradasDoMenu(
  entrada: EntradaFila,
  fila: PosicaoNaFila,
  secao?: 'historico',
  dicio?: Dicionario,
): EntradaMenu[] {
  const { item, indice } = entrada;
  const proxima = indice > fila.indiceAtual;
  const historico = secao === 'historico' || indice < fila.indiceAtual;
  const texto = (chave: string, padrao: string): string =>
    dicio ? t(dicio, chave) : padrao;

  const daFila: ItemMenu[] = [];
  if (proxima) daFila.push(acao('tocar', texto('fila.menu.tocar-agora', 'Tocar agora'), 'tocar'));
  if (historico) daFila.push(acao('tocar', texto('fila.menu.tocar-de-novo', 'Tocar de novo'), 'tocar'));
  if (proxima && indice - 1 > fila.indiceAtual)
    daFila.push(acao('mover-cima', texto('fila.menu.mover-cima', 'Mover para cima')));
  if (proxima && indice + 1 < fila.total)
    daFila.push(acao('mover-baixo', texto('fila.menu.mover-baixo', 'Mover para baixo')));
  if (secao !== 'historico' && (proxima || historico)) {
    daFila.push(acao('remover', texto('fila.menu.remover', 'Remover da fila'), 'fechar'));
  }

  const navegacao: ItemMenu[] = [];
  if (rotaDoAlbum(item) !== null)
    navegacao.push(acao('abrir-album', texto('fila.menu.ir-album', 'Ir para o álbum'), 'album'));
  if (rotaDoArtista(item) !== null) {
    navegacao.push(acao('abrir-artista', texto('fila.menu.ir-artista', 'Ir para o artista'), 'artista'));
  }

  if (daFila.length === 0 || navegacao.length === 0) return [...daFila, ...navegacao];
  return [...daFila, { tipo: 'separador', id: 'separador-navegacao' }, ...navegacao];
}
