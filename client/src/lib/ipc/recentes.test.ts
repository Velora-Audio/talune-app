import { describe, expect, it } from 'vitest';
import {
  itemDoUltimoOuvido,
  itensTocadosRecentemente,
  LIMITE_TOCADOS_NA_BARRA,
  ROTA_HISTORICO_COMPLETO,
} from './recentes';
import type { LibraryRecentEntry } from './types';

function entrada(sobras: Partial<LibraryRecentEntry>): LibraryRecentEntry {
  return {
    kind: 'album',
    title: 'Maré de Vidro',
    subtitle: 'Íris Cobalto',
    itemType: 'album',
    itemId: '10',
    imageId: 'aa-bb',
    playCount: 2,
    lastPlayedAt: 1,
    ...sobras,
  };
}

describe('itensTocadosRecentemente', () => {
  it('sem histórico não devolve nada', () => {
    expect(itensTocadosRecentemente([])).toEqual([]);
    expect(itensTocadosRecentemente([{ date: '2026-11-09', entries: [] }])).toEqual([]);
  });

  it('mapeia capa, título, subtipo do core e rota do detalhe', () => {
    const itens = itensTocadosRecentemente([
      {
        date: '2026-11-09',
        entries: [entrada({ itemId: 'a/1', subtitle: 'Álbum', imageId: 'alb/10' })],
      },
    ]);

    expect(itens).toEqual([
      {
        id: 'album:a/1',
        itemId: 'a/1',
        tipo: 'album',
        rotulo: 'Maré de Vidro',
        subtipo: 'Álbum',
        rota: '/detail/a%2F1?tipo=album',
        imageId: 'alb/10',
      },
    ]);
  });

  it('mix, que viaja como playlist, leva a capa da coleção do core sem trocar nem inferir', () => {
    const itens = itensTocadosRecentemente([
      {
        date: '2026-11-09',
        entries: [
          entrada({
            kind: 'playlist',
            title: 'Daily Mix 1',
            itemType: 'playlist',
            itemId: 'mix-1',
            imageId: 't:00112233445566778899aabbccddeeff',
          }),
          entrada({
            kind: 'playlist',
            title: 'Daily Mix 2',
            itemType: 'playlist',
            itemId: 'mix-2',
            imageId: 'mix/capa',
          }),
          entrada({
            kind: 'playlist',
            title: 'Daily Mix 3',
            itemType: 'playlist',
            itemId: 'mix-3',
            imageId: null,
          }),
        ],
      },
    ]);

    expect(itens.map((item) => [item.id, item.rota, item.imageId])).toEqual([
      ['playlist:mix-1', '/detail/mix-1?tipo=playlist', 't:00112233445566778899aabbccddeeff'],
      ['playlist:mix-2', '/detail/mix-2?tipo=playlist', 'mix/capa'],
      ['playlist:mix-3', '/detail/mix-3?tipo=playlist', null],
    ]);
  });

  it('limita a cinco, atravessando os dias na ordem do core', () => {
    const dia = (data: string, ids: string[]) => ({
      date: data,
      entries: ids.map((itemId) => entrada({ itemId })),
    });
    const itens = itensTocadosRecentemente([
      dia('2026-11-09', ['1', '2', '3', '4']),
      dia('2026-11-08', ['5', '6', '7', '8']),
    ]);

    expect(LIMITE_TOCADOS_NA_BARRA).toBe(5);
    expect(itens.map((item) => item.id)).toEqual([
      'album:1',
      'album:2',
      'album:3',
      'album:4',
      'album:5',
    ]);
  });

  it('o sexto lugar da barra é o atalho para o histórico completo', () => {
    expect(ROTA_HISTORICO_COMPLETO).toBe('/library/historico');
  });

  it('pula o que não tem detalhe (faixa, mix sem tipo, sem id) e repetição', () => {
    const itens = itensTocadosRecentemente([
      {
        date: '2026-11-09',
        entries: [
          entrada({ itemType: 'track', itemId: 't1' }),
          entrada({ itemType: null }),
          entrada({ itemId: null }),
          entrada({ itemId: '7' }),
          entrada({ itemId: '7' }),
          entrada({ itemType: 'playlist', itemId: '7' }),
        ],
      },
    ]);

    expect(itens.map((item) => item.id)).toEqual(['album:7', 'playlist:7']);
  });

  it('subtipo em branco vira null, nunca texto inventado', () => {
    const itens = itensTocadosRecentemente([
      { date: '2026-11-09', entries: [entrada({ subtitle: '   ' }), entrada({ itemId: '8', subtitle: null })] },
    ]);

    expect(itens.map((item) => item.subtipo)).toEqual([null, null]);
  });
});

describe('itemDoUltimoOuvido', () => {
  it('devolve null sem histórico', () => {
    expect(itemDoUltimoOuvido([])).toBeNull();
    expect(itemDoUltimoOuvido([{ date: '2026-11-09', entries: [] }])).toBeNull();
  });

  it('usa a primeira entrada do primeiro dia', () => {
    const item = itemDoUltimoOuvido([
      { date: '2026-11-09', entries: [entrada({}), entrada({ itemId: '11' })] },
    ]);

    expect(item).toEqual({
      id: '10',
      titulo: 'Maré de Vidro',
      subtitulo: 'Íris Cobalto',
      imagemId: 'aa-bb',
      tipo: 'album',
    });
  });

  it('pula entradas sem id ou de tipo que o hero não toca', () => {
    const item = itemDoUltimoOuvido([
      {
        date: '2026-11-09',
        entries: [entrada({ itemId: null }), entrada({ itemType: 'mix' }), entrada({ itemId: '12' })],
      },
    ]);

    expect(item?.id).toBe('12');
  });

  it('entrega o mix, que viaja como playlist, com o ticket de capa intacto', () => {
    const item = itemDoUltimoOuvido([
      {
        date: '2026-11-09',
        entries: [
          entrada({
            kind: 'playlist',
            title: 'Meu Mix',
            subtitle: null,
            itemType: 'playlist',
            itemId: 'mix-1',
            imageId: 't:00112233445566778899aabbccddeeff',
          }),
        ],
      },
    ]);

    expect(item).toEqual({
      id: 'mix-1',
      titulo: 'Meu Mix',
      subtitulo: null,
      imagemId: 't:00112233445566778899aabbccddeeff',
      tipo: 'playlist',
    });
  });

  it('segue para o dia anterior quando o dia mais novo não serve', () => {
    const item = itemDoUltimoOuvido([
      { date: '2026-11-09', entries: [entrada({ itemType: null })] },
      { date: '2026-11-08', entries: [entrada({ itemId: '13' })] },
    ]);

    expect(item?.id).toBe('13');
  });
});
