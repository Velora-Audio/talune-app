import type { CatalogItemType, QueueSource } from '../ipc/types';
import type { Dicionario } from '../i18n/dicionario';
import { t } from '../i18n/dicionario';
import { ptBR } from '../i18n/pt-BR';

export interface LinhaOrigem {
  icone: '♪' | '◉';
  texto: string;
}

export const ROTULO_ORIGEM = 'Tocando de';

export function rotuloOrigemTocandoDe(dicio?: Dicionario | null): string {
  return t(dicio ?? ptBR, 'player.origem.tocando-de');
}

export function origemDaColecao(
  tipo: CatalogItemType,
  id: string,
  titulo: string,
): QueueSource | null {
  if (tipo !== 'album' && tipo !== 'artist' && tipo !== 'playlist') {
    return null;
  }
  return { kind: tipo, title: titulo, itemType: tipo, itemId: id };
}

export function origemDaSecao(titulo: string): QueueSource {
  return { kind: 'section', title: titulo };
}

export function origemDaBusca(): QueueSource {
  return { kind: 'search', title: 'Busca' };
}

export function origemDaBiblioteca(): QueueSource {
  return { kind: 'library', title: 'Músicas' };
}

export function linhaDaOrigem(
  origem: QueueSource | null | undefined,
  dicio?: Dicionario | null,
): LinhaOrigem | null {
  if (!origem) return null;
  const base = dicio ?? ptBR;
  const titulo = origem.title.trim();
  switch (origem.kind) {
    case 'library':
      return { icone: '♪', texto: t(base, 'player.origem.musicas') };
    case 'search':
      return { icone: '♪', texto: t(base, 'player.origem.busca') };
    case 'album':
      return titulo === '' ? null : { icone: '◉', texto: titulo };
    case 'artist':
    case 'playlist':
    case 'section':
      return titulo === '' ? null : { icone: '♪', texto: titulo };
    default:
      return null;
  }
}

export function destinoDaOrigem(origem: QueueSource | null | undefined): string | null {
  if (!origem) return null;
  if (origem.kind === 'library') return '#/library';
  if (origem.kind === 'search') return '#/search';
  const tipo = origem.itemType?.trim() ?? '';
  const id = origem.itemId?.trim() ?? '';
  if (tipo === '' || id === '') return null;
  return `#/detail/${encodeURIComponent(id)}?tipo=${encodeURIComponent(tipo)}`;
}
