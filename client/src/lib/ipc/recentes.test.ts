import { describe, expect, it } from 'vitest';
import { itemDoUltimoOuvido } from './recentes';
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

  it('segue para o dia anterior quando o dia mais novo não serve', () => {
    const item = itemDoUltimoOuvido([
      { date: '2026-11-09', entries: [entrada({ itemType: null })] },
      { date: '2026-11-08', entries: [entrada({ itemId: '13' })] },
    ]);

    expect(item?.id).toBe('13');
  });
});
