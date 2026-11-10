import type { EntradaMenu } from '../components/comum/MenuContexto.svelte';
import type { LibraryItem } from './ipc/types';

type FaixaDoMenu = Pick<LibraryItem, 'id' | 'albumId' | 'artistId'>;

export const ACAO_TOCAR = 'tocar';
export const ACAO_ALBUM = 'album';
export const ACAO_ARTISTA = 'artista';

export function entradasDoMenuFaixa(faixa: FaixaDoMenu): EntradaMenu[] {
  return [
    { tipo: 'item', id: ACAO_TOCAR, rotulo: 'Tocar' },
    { tipo: 'separador', id: 'separador-destinos' },
    {
      tipo: 'item',
      id: ACAO_ALBUM,
      rotulo: 'Ir para o álbum',
      desabilitado: !faixa.albumId,
      motivo: faixa.albumId ? null : 'A biblioteca não informou o álbum desta faixa',
    },
    {
      tipo: 'item',
      id: ACAO_ARTISTA,
      rotulo: 'Ir para o artista',
      desabilitado: !faixa.artistId,
      motivo: faixa.artistId ? null : 'A biblioteca não informou o artista desta faixa',
    },
  ];
}

export function destinoDaAcaoDoMenu(acao: string, faixa: FaixaDoMenu): string | null {
  if (acao === ACAO_ALBUM && faixa.albumId) {
    return `#/detail/${encodeURIComponent(faixa.albumId)}?tipo=album&faixa=${encodeURIComponent(faixa.id)}`;
  }
  if (acao === ACAO_ARTISTA && faixa.artistId) {
    return `#/detail/${encodeURIComponent(faixa.artistId)}?tipo=artist`;
  }
  return null;
}
