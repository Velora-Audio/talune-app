import type { EntradaMenu } from '../components/comum/MenuContexto.svelte';
import type { LibraryItem } from './ipc/types';
import type { Dicionario } from './i18n/dicionario';
import { t } from './i18n/dicionario';
import { ptBR } from './i18n/pt-BR';

type FaixaDoMenu = Pick<LibraryItem, 'id' | 'albumId' | 'artistId'>;

export const ACAO_TOCAR = 'tocar';
export const ACAO_ALBUM = 'album';
export const ACAO_ARTISTA = 'artista';

export function entradasDoMenuFaixa(faixa: FaixaDoMenu, dicio?: Dicionario | null): EntradaMenu[] {
  const base = dicio ?? ptBR;
  return [
    { tipo: 'item', id: ACAO_TOCAR, rotulo: t(base, 'player.menu.tocar') },
    { tipo: 'separador', id: 'separador-destinos' },
    {
      tipo: 'item',
      id: ACAO_ALBUM,
      rotulo: t(base, 'player.menu.ir-album'),
      desabilitado: !faixa.albumId,
      motivo: faixa.albumId ? null : t(base, 'player.menu.sem-album'),
    },
    {
      tipo: 'item',
      id: ACAO_ARTISTA,
      rotulo: t(base, 'player.menu.ir-artista'),
      desabilitado: !faixa.artistId,
      motivo: faixa.artistId ? null : t(base, 'player.menu.sem-artista'),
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
