import { beforeEach, describe, expect, it, vi } from 'vitest';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke }));
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn() }));

import { catalogAlbumCredits, catalogSuggest } from './commands';

describe('wrappers do catálogo', () => {
  beforeEach(() => {
    invoke.mockReset();
    invoke.mockResolvedValue([]);
  });

  it('suggest envia o termo e deixa o limite com o core', async () => {
    await catalogSuggest('maré');

    expect(invoke).toHaveBeenCalledTimes(1);
    expect(invoke).toHaveBeenCalledWith('catalog_suggest', { query: 'maré', limit: null });
  });

  it('suggest repassa o limite pedido', async () => {
    await catalogSuggest('maré', 3);

    expect(invoke).toHaveBeenCalledWith('catalog_suggest', { query: 'maré', limit: 3 });
  });

  it('suggest devolve a lista do shell sem remodelar', async () => {
    const lista = [{ kind: 'artist', id: 'art-1', title: 'Íris Cobalto', subtitle: 'Artista' }];
    invoke.mockResolvedValue(lista);

    await expect(catalogSuggest('íris')).resolves.toEqual(lista);
  });

  it('albumCredits envia só o id do álbum', async () => {
    await catalogAlbumCredits('alb-1');

    expect(invoke).toHaveBeenCalledTimes(1);
    expect(invoke).toHaveBeenCalledWith('catalog_album_credits', { id: 'alb-1' });
  });

  it('albumCredits devolve resenha e papéis do shell sem remodelar', async () => {
    const creditos = {
      review: { source: 'TiVo', text: 'Resenha.' },
      roles: [{ role: 'Producer', contributors: [{ name: 'Ana', artistId: null }] }],
    };
    invoke.mockResolvedValue(creditos);

    await expect(catalogAlbumCredits('alb-1')).resolves.toEqual(creditos);
  });
});
