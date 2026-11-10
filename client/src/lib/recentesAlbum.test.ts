import { describe, expect, it, vi } from 'vitest';
import type { LibraryItem, LibraryRecentAlbumEntry } from './ipc/types';
import { RecentesAlbum } from './recentesAlbum.svelte';

function album(id: string): LibraryItem {
  return {
    type: 'album',
    id,
    title: `Álbum ${id}`,
    subtitle: 'Íris Cobalto',
    imageId: `alb/${id}`,
    durationMs: null,
    explicit: false,
    quality: null,
    qualityTier: null,
    releaseDate: null,
    itemCount: null,
    trackNumber: null,
    volumeNumber: null,
    artistId: 'artista-1',
    albumId: null,
  };
}

function entrada(id: string): LibraryRecentAlbumEntry {
  return { album: album(id), albumSaved: false, addedAt: Number(id), tracks: [] };
}

describe('RecentesAlbum', () => {
  it('carrega uma grade na ordem do core e pagina pelo tamanho acumulado', async () => {
    const listar = vi
      .fn()
      .mockResolvedValueOnce({ items: [entrada('3'), entrada('2')], total: 3 })
      .mockResolvedValueOnce({ items: [entrada('1')], total: 3 });
    const colecao = new RecentesAlbum({ listar });

    await colecao.carregarPrimeira();
    expect(colecao.entradas.map((item) => item.album.id)).toEqual(['3', '2']);
    expect(colecao.temMais).toBe(true);

    await colecao.carregarMais();

    expect(listar).toHaveBeenNthCalledWith(1, { limit: 50, offset: 0 });
    expect(listar).toHaveBeenNthCalledWith(2, { limit: 50, offset: 2 });
    expect(colecao.entradas.map((item) => item.album.id)).toEqual(['3', '2', '1']);
    expect(colecao.temMais).toBe(false);
  });

  it('reutiliza a entrada em memória sem nova consulta', async () => {
    const listar = vi.fn().mockResolvedValue({ items: [entrada('2')], total: 1 });
    const colecao = new RecentesAlbum({ listar });
    await colecao.carregarPrimeira();
    listar.mockClear();

    await expect(colecao.buscarEntrada('2')).resolves.toMatchObject({ album: { id: '2' } });
    expect(listar).not.toHaveBeenCalled();
  });

  it('ao abrir direto, recarrega páginas e localiza a entrada pelo id', async () => {
    const listar = vi
      .fn()
      .mockResolvedValueOnce({ items: [entrada('3')], total: 2 })
      .mockResolvedValueOnce({ items: [entrada('2')], total: 2 });
    const colecao = new RecentesAlbum({ listar });

    await expect(colecao.buscarEntrada('2')).resolves.toMatchObject({ album: { id: '2' } });

    expect(listar).toHaveBeenNthCalledWith(1, { limit: 100, offset: 0 });
    expect(listar).toHaveBeenNthCalledWith(2, { limit: 100, offset: 1 });
  });

  it('devolve nulo quando o id não está nas adições devolvidas', async () => {
    const colecao = new RecentesAlbum({
      listar: vi.fn().mockResolvedValue({ items: [entrada('3')], total: 1 }),
    });

    await expect(colecao.buscarEntrada('99')).resolves.toBeNull();
  });
});
