import type { EntradaFila, ItemFila } from '../../lib/fila/filaPainel.svelte';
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
): EntradaMenu[] {
  const { item, indice } = entrada;
  const proxima = indice > fila.indiceAtual;
  const historico = secao === 'historico' || indice < fila.indiceAtual;

  const daFila: ItemMenu[] = [];
  if (proxima) daFila.push(acao('tocar', 'Tocar agora', 'tocar'));
  if (historico) daFila.push(acao('tocar', 'Tocar de novo', 'tocar'));
  if (proxima && indice - 1 > fila.indiceAtual) daFila.push(acao('mover-cima', 'Mover para cima'));
  if (proxima && indice + 1 < fila.total) daFila.push(acao('mover-baixo', 'Mover para baixo'));
  if (secao !== 'historico' && (proxima || historico)) {
    daFila.push(acao('remover', 'Remover da fila', 'fechar'));
  }

  const navegacao: ItemMenu[] = [];
  if (rotaDoAlbum(item) !== null) navegacao.push(acao('abrir-album', 'Ir para o álbum', 'album'));
  if (rotaDoArtista(item) !== null) {
    navegacao.push(acao('abrir-artista', 'Ir para o artista', 'artista'));
  }

  if (daFila.length === 0 || navegacao.length === 0) return [...daFila, ...navegacao];
  return [...daFila, { tipo: 'separador', id: 'separador-navegacao' }, ...navegacao];
}
