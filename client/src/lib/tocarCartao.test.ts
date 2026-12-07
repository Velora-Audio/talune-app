import { describe, expect, it, vi } from 'vitest';
import { tocarEntradaDeRecentes, tocarItemDeColecao } from './tocarCartao';
import type { CatalogDetailItem, CatalogDetailPage, LibraryItem, LibraryRecentAlbumEntry } from './ipc/types';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke }));
vi.mock('@tauri-apps/api/event', () => ({ emit: vi.fn(), listen: vi.fn() }));

function tocadorFalso() {
  return {
    tocarLista: vi.fn(async () => true),
    tocarEmbaralhado: vi.fn(async () => true),
  };
}

function faixa(id: string): CatalogDetailItem {
  return {
    type: 'track',
    id,
    title: 'T',
    subtitle: null,
    imageId: null,
    durationMs: null,
    explicit: null,
    quality: null,
    qualityTier: null,
    releaseDate: null,
    itemCount: null,
    trackNumber: null,
    volumeNumber: null,
    artistId: null,
    albumId: null,
    available: null,
    description: null,
  };
}

function detalhe(faixas: CatalogDetailItem[]): CatalogDetailPage {
  return {
    item: null,
    sections: [
      {
        id: 'tracks',
        kind: 'tracks',
        title: 'Faixas',
        subtitle: null,
        layout: null,
        items: faixas,
        nextCursor: null,
        total: faixas.length,
        requiresSession: false,
      },
    ],
    audience: null,
    country: null,
    locale: null,
    images: null,
  };
}

function album(extra: Partial<LibraryItem> = {}): LibraryItem {
  return {
    type: 'album',
    id: 'album-1',
    title: 'Álbum Um',
    subtitle: 'Artista Alfa',
    imageId: 'alb/1',
    durationMs: null,
    explicit: false,
    quality: 'LOSSLESS',
    qualityTier: 'lossless',
    releaseDate: null,
    itemCount: 10,
    trackNumber: null,
    volumeNumber: null,
    artistId: 'artista-1',
    albumId: null,
    ...extra,
  };
}

function entrada(extra: Partial<LibraryRecentAlbumEntry> = {}): LibraryRecentAlbumEntry {
  return {
    album: album(),
    albumSaved: true,
    addedAt: 1_760_000_000_000,
    ...extra,
  };
}

describe('tocar item da coleção', () => {
  it('álbum toca as faixas do detalhe com origem do contrato', async () => {
    const tocador = tocadorFalso();
    invoke.mockResolvedValueOnce(detalhe([faixa('f1'), faixa('f2')]));
    const aoFalhar = vi.fn();

    await tocarItemDeColecao(tocador, 'album', 'album-1', 'Álbum Um', aoFalhar);

    expect(invoke).toHaveBeenCalledWith('catalog_album', { id: 'album-1' });
    expect(tocador.tocarLista).toHaveBeenCalledWith(
      ['f1', 'f2'],
      0,
      expect.objectContaining({ kind: 'album', itemId: 'album-1' }),
    );
    expect(aoFalhar).not.toHaveBeenCalled();
  });

  it('artista e playlist usam o próprio detalhe', async () => {
    const tocador = tocadorFalso();
    invoke.mockResolvedValueOnce(detalhe([faixa('f1')]));
    invoke.mockResolvedValueOnce(detalhe([faixa('f2')]));

    await tocarItemDeColecao(tocador, 'artist', 'art-1', 'Artista', () => {});
    await tocarItemDeColecao(tocador, 'playlist', 'pl-1', 'Playlist', () => {});

    expect(invoke).toHaveBeenCalledWith('catalog_artist', expect.objectContaining({ id: 'art-1' }));
    expect(invoke).toHaveBeenCalledWith('catalog_playlist', expect.objectContaining({ id: 'pl-1' }));
  });

  it('detalhe vazio, fila recusada ou catálogo em falha chamam o fallback', async () => {
    const tocador = tocadorFalso();
    invoke.mockResolvedValueOnce(detalhe([]));
    const vazio = vi.fn();
    await tocarItemDeColecao(tocador, 'album', 'album-1', 'Álbum Um', vazio);
    expect(vazio).toHaveBeenCalledTimes(1);

    const recusado = vi.fn();
    invoke.mockResolvedValueOnce(detalhe([faixa('f1')]));
    tocador.tocarLista.mockResolvedValueOnce(false);
    await tocarItemDeColecao(tocador, 'album', 'album-1', 'Álbum Um', recusado);
    expect(recusado).toHaveBeenCalledTimes(1);

    const falhou = vi.fn();
    invoke.mockRejectedValueOnce(new Error('caiu'));
    await tocarItemDeColecao(tocador, 'album', 'album-1', 'Álbum Um', falhou);
    expect(falhou).toHaveBeenCalledTimes(1);
  });
});

describe('tocar entrada de recentes', () => {
  it('álbum salvo usa o catálogo; parcial usa só as curtidas', async () => {
    const tocador = tocadorFalso();
    invoke.mockResolvedValueOnce(detalhe([faixa('f1'), faixa('f2')]));
    const aoFalhar = vi.fn();

    await tocarEntradaDeRecentes(tocador, entrada(), aoFalhar);

    expect(invoke).toHaveBeenCalledWith('catalog_album', { id: 'album-1' });
    expect(tocador.tocarLista).toHaveBeenCalledWith(['f1', 'f2'], 0, expect.objectContaining({ kind: 'album' }));
    expect(aoFalhar).not.toHaveBeenCalled();
  });

  it('sem faixas ou com falha chama o fallback sem tocar', async () => {
    const tocador = tocadorFalso();
    const semFaixas = vi.fn();
    await tocarEntradaDeRecentes(tocador, entrada({ albumSaved: false, tracks: [] }), semFaixas);
    expect(semFaixas).toHaveBeenCalledTimes(1);
    expect(tocador.tocarLista).not.toHaveBeenCalled();

    const falhou = vi.fn();
    invoke.mockRejectedValueOnce(new Error('caiu'));
    await tocarEntradaDeRecentes(tocador, entrada(), falhou);
    expect(falhou).toHaveBeenCalledTimes(1);
  });
});
