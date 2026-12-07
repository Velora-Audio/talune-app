import { describe, expect, it, vi } from 'vitest';
import {
  ORIGEM_MUSICAS,
  listarTodasAsFaixas,
  mensagemDeFila,
  mensagemFilaVazia,
  origemDaEntradaRecente,
  reproduzirColecaoCompleta,
  reproduzirEntradaRecente,
  reproduzirFaixas,
  type ConsultarPagina,
} from './colecaoTocar';
import type {
  CatalogDetailItem,
  CatalogDetailPage,
  LibraryItem,
  LibraryPage,
  LibraryRecentAlbumEntry,
} from './ipc/types';
import type { LibraryKind, LibrarySort } from './ipc/types';

function tocadorFalso() {
  return {
    tocarLista: vi.fn(async () => true),
    tocarEmbaralhado: vi.fn(async () => true),
  };
}

describe('reproduzir faixas da coleção', () => {
  it('a origem é a biblioteca, com o título Músicas', () => {
    expect(ORIGEM_MUSICAS).toEqual({ kind: 'library', title: 'Músicas' });
  });

  it('Reproduzir envia a lista na ordem recebida, do primeiro índice', async () => {
    const tocador = tocadorFalso();

    const ok = await reproduzirFaixas(tocador, ['c', 'a', 'b'], 'ordem');

    expect(ok).toBe(true);
    expect(tocador.tocarLista).toHaveBeenCalledWith(['c', 'a', 'b'], 0, ORIGEM_MUSICAS);
    expect(tocador.tocarEmbaralhado).not.toHaveBeenCalled();
  });

  it('Aleatório entrega a ordem original ao core e não sorteia na UI', async () => {
    const tocador = tocadorFalso();

    const ok = await reproduzirFaixas(tocador, ['c', 'a', 'b'], 'aleatorio');

    expect(ok).toBe(true);
    expect(tocador.tocarEmbaralhado).toHaveBeenCalledWith(['c', 'a', 'b'], ORIGEM_MUSICAS);
    expect(tocador.tocarLista).not.toHaveBeenCalled();
  });

  it('sem faixas não chama o tocador', async () => {
    const tocador = tocadorFalso();

    expect(await reproduzirFaixas(tocador, [], 'ordem')).toBe(false);
    expect(await reproduzirFaixas(tocador, [], 'aleatorio')).toBe(false);
    expect(tocador.tocarLista).not.toHaveBeenCalled();
    expect(tocador.tocarEmbaralhado).not.toHaveBeenCalled();
  });

  it('devolve a falha do tocador sem engolir', async () => {
    const tocador = tocadorFalso();
    tocador.tocarLista.mockResolvedValue(false);

    expect(await reproduzirFaixas(tocador, ['a'], 'ordem')).toBe(false);
  });
});

describe('mensagens de fila', () => {
  it('fila vazia usa o dicionário padrão', () => {
    expect(mensagemFilaVazia()).toBe('Não há faixas para montar a fila.');
  });

  it('engine fora do ar usa a chave falha.engine', () => {
    expect(mensagemDeFila({ code: 'engine_unavailable' })).toBe('Engine indisponível');
    expect(mensagemDeFila({ message: 'engine_unavailable: caiu' })).toBe('Engine indisponível');
  });

  it('erro com mensagem usa a mensagem do core', () => {
    expect(mensagemDeFila({ message: 'nada por aqui' })).toBe('nada por aqui');
  });

  it('erro sem mensagem usa a reserva do dicionário', () => {
    expect(mensagemDeFila(null)).toBe('Não foi possível montar a fila.');
    expect(mensagemDeFila({})).toBe('Não foi possível montar a fila.');
  });
});

describe('base completa da coleção', () => {
  function faixa(id: string): LibraryItem {
    return {
      type: 'track',
      id,
      title: `Faixa ${id}`,
      subtitle: 'Artista',
      imageId: null,
      durationMs: 180_000,
      explicit: false,
      quality: 'LOSSLESS',
      qualityTier: 'lossless',
      releaseDate: null,
      itemCount: null,
      trackNumber: null,
      volumeNumber: null,
      artistId: 'artista-1',
      albumId: 'album-1',
    };
  }

  function consultarFalso(ids: string[], total?: number): ConsultarPagina {
    return (async ({
      limit,
      offset,
    }: {
      kind: LibraryKind;
      limit: number;
      offset: number;
      sort: LibrarySort;
    }): Promise<LibraryPage> => ({
      items: ids.slice(offset, offset + limit).map(faixa),
      total: total ?? ids.length,
    })) as ConsultarPagina;
  }

  it('pagina até o total, na ordem da listagem', async () => {
    const consultar = consultarFalso(['a', 'b', 'c', 'd']);

    const ids = await listarTodasAsFaixas(consultar, 'tracks', 'added', 2);

    expect(ids).toEqual(['a', 'b', 'c', 'd']);
  });

  it('pede cada página com kind, limite, offset e sort', async () => {
    const consultar = vi.fn(consultarFalso(['a', 'b', 'c']));

    await listarTodasAsFaixas(consultar, 'tracks', 'artist', 2);

    expect(consultar).toHaveBeenNthCalledWith(1, {
      kind: 'tracks',
      limit: 2,
      offset: 0,
      sort: 'artist',
    });
    expect(consultar).toHaveBeenNthCalledWith(2, {
      kind: 'tracks',
      limit: 2,
      offset: 2,
      sort: 'artist',
    });
  });

  it('remove ids repetidos entre páginas sem perder a ordem', async () => {
    const primeira: ConsultarPagina = (async (): Promise<LibraryPage> => ({
      items: [faixa('a'), faixa('b')],
      total: 3,
    })) as ConsultarPagina;
    const segunda: ConsultarPagina = (async (): Promise<LibraryPage> => ({
      items: [faixa('b'), faixa('c')],
      total: 3,
    })) as ConsultarPagina;
    const alternada = vi
      .fn<ConsultarPagina>()
      .mockImplementationOnce(primeira)
      .mockImplementationOnce(segunda);

    const ids = await listarTodasAsFaixas(alternada, 'tracks', 'added', 2);

    expect(ids).toEqual(['a', 'b', 'c']);
  });

  it('para na página vazia mesmo com total maior', async () => {
    const consultar = vi.fn(consultarFalso(['a'], 9));

    const ids = await listarTodasAsFaixas(consultar, 'tracks', 'added', 2);

    expect(ids).toEqual(['a']);
    expect(consultar).toHaveBeenCalledTimes(2);
  });

  it('Aleatório da coleção entrega TODAS as favoritas ao core, sem sortear na UI', async () => {
    const tocador = tocadorFalso();
    const consultar = consultarFalso(['a', 'b', 'c']);

    const ok = await reproduzirColecaoCompleta(tocador, consultar, 'tracks', 'added', 'aleatorio', 2);

    expect(ok).toBe(true);
    expect(tocador.tocarEmbaralhado).toHaveBeenCalledWith(['a', 'b', 'c'], ORIGEM_MUSICAS);
    expect(tocador.tocarLista).not.toHaveBeenCalled();
  });

  it('Reproduzir da coleção toca a lista completa do índice 0', async () => {
    const tocador = tocadorFalso();
    const consultar = consultarFalso(['c', 'a', 'b']);

    const ok = await reproduzirColecaoCompleta(tocador, consultar, 'tracks', 'added', 'ordem', 2);

    expect(ok).toBe(true);
    expect(tocador.tocarLista).toHaveBeenCalledWith(['c', 'a', 'b'], 0, ORIGEM_MUSICAS);
    expect(tocador.tocarEmbaralhado).not.toHaveBeenCalled();
  });

  it('coleção vazia não chama o tocador nos dois modos', async () => {
    const tocador = tocadorFalso();
    const consultar = consultarFalso([]);

    expect(await reproduzirColecaoCompleta(tocador, consultar, 'tracks', 'added', 'ordem')).toBe(
      false,
    );
    expect(await reproduzirColecaoCompleta(tocador, consultar, 'tracks', 'added', 'aleatorio')).toBe(
      false,
    );
    expect(tocador.tocarLista).not.toHaveBeenCalled();
    expect(tocador.tocarEmbaralhado).not.toHaveBeenCalled();
  });

  it('a falha da consulta chega a quem chamou', async () => {
    const tocador = tocadorFalso();
    const consultar = vi.fn(async () => {
      throw new Error('engine fora do ar');
    }) as unknown as ConsultarPagina;

    await expect(
      reproduzirColecaoCompleta(tocador, consultar, 'tracks', 'added', 'aleatorio'),
    ).rejects.toThrow('engine fora do ar');
    expect(tocador.tocarLista).not.toHaveBeenCalled();
    expect(tocador.tocarEmbaralhado).not.toHaveBeenCalled();
  });
});

describe('tocar e embaralhar por cartão de adição recente', () => {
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

  function detalhe(tipos: CatalogDetailItem['type'][]): CatalogDetailPage {
    let indiceDeFaixa = 0;
    return {
      item: null,
      sections: [
        {
          id: 'tracks',
          kind: 'tracks',
          title: 'Faixas',
          subtitle: null,
          layout: null,
          items: tipos.map((tipo) => {
            indiceDeFaixa += tipo === 'track' ? 1 : 0;
            return {
              type: tipo,
              id: tipo === 'track' ? `faixa-${indiceDeFaixa}` : 'outro',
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
          }),
          nextCursor: null,
          total: tipos.length,
          requiresSession: false,
        },
      ],
      audience: null,
      country: null,
      locale: null,
      images: null,
    };
  }

  it('a origem do cartão é o álbum do contrato', () => {
    expect(origemDaEntradaRecente(entrada())).toEqual({
      kind: 'album',
      title: 'Álbum Um',
      itemType: 'album',
      itemId: 'album-1',
    });
  });

  it('a origem não entrega o id no lugar do título', () => {
    expect(origemDaEntradaRecente(entrada({ album: album({ id: 'album-1', title: 'album-1' }) }))).toMatchObject({
      title: 'Título indisponível',
    });
  });

  it('álbum salvo envia as faixas do detalhe do catálogo, na ordem recebida', async () => {
    const tocador = tocadorFalso();
    const detalheAlbum = vi.fn(async () => detalhe(['track', 'video', 'track']));

    const ok = await reproduzirEntradaRecente(tocador, detalheAlbum, entrada(), 'ordem');

    expect(ok).toBe(true);
    expect(detalheAlbum).toHaveBeenCalledTimes(1);
    expect(tocador.tocarLista).toHaveBeenCalledWith(
      ['faixa-1', 'faixa-2'],
      0,
      origemDaEntradaRecente(entrada()),
    );
    expect(tocador.tocarEmbaralhado).not.toHaveBeenCalled();
  });

  it('álbum salvo embaralhado entrega a base ao core, sem sortear na UI', async () => {
    const tocador = tocadorFalso();
    const detalheAlbum = vi.fn(async () => detalhe(['track']));

    const ok = await reproduzirEntradaRecente(tocador, detalheAlbum, entrada(), 'aleatorio');

    expect(ok).toBe(true);
    expect(tocador.tocarEmbaralhado).toHaveBeenCalledWith(
      ['faixa-1'],
      origemDaEntradaRecente(entrada()),
    );
    expect(tocador.tocarLista).not.toHaveBeenCalled();
  });

  it('álbum só com curtidas envia exatamente os ids de entry.tracks', async () => {
    const tocador = tocadorFalso();
    const detalheAlbum = vi.fn(async () => detalhe([]));
    const parcial = entrada({
      albumSaved: false,
      tracks: [album({ type: 'track', id: '3005' }), album({ type: 'track', id: '3002' })],
    });

    await reproduzirEntradaRecente(tocador, detalheAlbum, parcial, 'aleatorio');

    expect(detalheAlbum).not.toHaveBeenCalled();
    expect(tocador.tocarEmbaralhado).toHaveBeenCalledWith(
      ['3005', '3002'],
      origemDaEntradaRecente(parcial),
    );
  });

  it('id vazio nas curtidas não entra na fila', async () => {
    const tocador = tocadorFalso();
    const parcial = entrada({
      albumSaved: false,
      tracks: [album({ type: 'track', id: '' }), album({ type: 'track', id: '3002' })],
    });

    await reproduzirEntradaRecente(tocador, vi.fn(), parcial, 'ordem');

    expect(tocador.tocarLista).toHaveBeenCalledWith(['3002'], 0, origemDaEntradaRecente(parcial));
  });

  it('base vazia não chama o tocador', async () => {
    const tocador = tocadorFalso();

    expect(
      await reproduzirEntradaRecente(tocador, vi.fn(async () => detalhe(['video'])), entrada(), 'ordem'),
    ).toBe(false);
    expect(
      await reproduzirEntradaRecente(tocador, vi.fn(), entrada({ albumSaved: false, tracks: [] }), 'aleatorio'),
    ).toBe(false);
    expect(tocador.tocarLista).not.toHaveBeenCalled();
    expect(tocador.tocarEmbaralhado).not.toHaveBeenCalled();
  });
});
