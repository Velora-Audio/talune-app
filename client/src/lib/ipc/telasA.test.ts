import { beforeEach, describe, expect, it, vi } from 'vitest';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke }));
vi.mock('@tauri-apps/api/event', () => ({
  emit: vi.fn(),
  listen: vi.fn(),
}));

import {
  cacheLimpar,
  cachePodar,
  catalogAlbumReview,
  catalogArtistBio,
  videoGet,
} from './commands';

describe('wrappers do lote A', () => {
  beforeEach(() => {
    invoke.mockReset();
  });

  it('cacheLimpar chama cache_limpar sem parâmetros e devolve o removido', async () => {
    invoke.mockResolvedValue({ removed: 12 });

    await expect(cacheLimpar()).resolves.toEqual({ removed: 12 });
    expect(invoke).toHaveBeenCalledTimes(1);
    expect(invoke).toHaveBeenCalledWith('cache_limpar');
  });

  it('cachePodar chama cache_podar sem parâmetros e devolve removidos e bytes', async () => {
    invoke.mockResolvedValue({ removed: 3, freedBytes: 4096 });

    await expect(cachePodar()).resolves.toEqual({ removed: 3, freedBytes: 4096 });
    expect(invoke).toHaveBeenCalledTimes(1);
    expect(invoke).toHaveBeenCalledWith('cache_podar');
  });

  it('catalogAlbumReview envia o albumId e aceita resenha ausente', async () => {
    invoke.mockResolvedValue({ source: 'TiVo', text: 'Ótimo disco.' });

    await expect(catalogAlbumReview('alb-7')).resolves.toEqual({
      source: 'TiVo',
      text: 'Ótimo disco.',
    });
    expect(invoke).toHaveBeenCalledWith('catalog_album_review', { albumId: 'alb-7' });

    invoke.mockResolvedValue(null);

    await expect(catalogAlbumReview('alb-8')).resolves.toBeNull();
  });

  it('catalogArtistBio envia o artistId e aceita bio ausente', async () => {
    invoke.mockResolvedValue({ source: 'TiVo', text: 'Nascida à beira-mar.' });

    await expect(catalogArtistBio('art-3')).resolves.toEqual({
      source: 'TiVo',
      text: 'Nascida à beira-mar.',
    });
    expect(invoke).toHaveBeenCalledWith('catalog_artist_bio', { artistId: 'art-3' });

    invoke.mockResolvedValue(null);

    await expect(catalogArtistBio('art-4')).resolves.toBeNull();
  });

  it('videoGet envia o videoId e devolve mime mais base64', async () => {
    invoke.mockResolvedValue({ mime: 'video/mp4', dataBase64: 'aGk=' });

    await expect(videoGet('vid-9')).resolves.toEqual({ mime: 'video/mp4', dataBase64: 'aGk=' });
    expect(invoke).toHaveBeenCalledWith('video_get', { videoId: 'vid-9' });
  });
});
