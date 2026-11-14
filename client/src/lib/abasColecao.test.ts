import { describe, expect, it } from 'vitest';
import type { LibraryItem } from './ipc/types';
import {
  ABAS_COLECAO,
  abaDoSlug,
  contagensDaColecao,
  filtrosDasAbas,
  rotaDaAba,
  subtituloDoAlbum,
} from './abasColecao';

function album(extra: Partial<LibraryItem> = {}): LibraryItem {
  return {
    type: 'album',
    id: 'a1',
    title: 'Álbum',
    subtitle: 'Artista Alfa',
    imageId: null,
    durationMs: null,
    explicit: false,
    quality: null,
    qualityTier: null,
    releaseDate: '2019-05-03',
    itemCount: null,
    trackNumber: null,
    volumeNumber: null,
    artistId: null,
    albumId: null,
    ...extra,
  };
}

describe('abas da coleção', () => {
  it('lista artistas, álbuns, músicas e playlists nessa ordem', () => {
    expect(ABAS_COLECAO).toEqual(['artistas', 'albuns', 'faixas', 'playlists']);
  });

  it('resolve o slug para a aba e ignora o que não é aba', () => {
    expect(abaDoSlug('faixas')).toBe('faixas');
    expect(abaDoSlug('videos')).toBeNull();
    expect(abaDoSlug(undefined)).toBeNull();
  });

  it('monta a rota de cada aba', () => {
    expect(rotaDaAba('albuns')).toBe('#/library/albuns');
  });

  it('traduz as contagens do core sem inventar valor ausente', () => {
    expect(
      contagensDaColecao({ tracks: 120, albums: 8, artists: 3, playlists: 0 }),
    ).toEqual({ artistas: 3, albuns: 8, faixas: 120, playlists: 0 });
    expect(contagensDaColecao(null)).toEqual({
      artistas: null,
      albuns: null,
      faixas: null,
      playlists: null,
    });
  });

  it('marca só a aba ativa e carrega a contagem em cada filtro', () => {
    const filtros = filtrosDasAbas(
      'albuns',
      { artistas: 3, albuns: 8, faixas: null, playlists: 0 },
      (id) => id.toUpperCase(),
    );
    expect(filtros.map((filtro) => filtro.id)).toEqual(['artistas', 'albuns', 'faixas', 'playlists']);
    expect(filtros.filter((filtro) => filtro.ativo).map((filtro) => filtro.id)).toEqual(['albuns']);
    expect(filtros.map((filtro) => filtro.contagem)).toEqual([3, 8, null, 0]);
    expect(filtros[0]?.rotulo).toBe('ARTISTAS');
  });
});

describe('subtítulo do álbum', () => {
  it('junta artista e ano de lançamento', () => {
    expect(subtituloDoAlbum(album())).toBe('Artista Alfa · 2019');
  });

  it('usa só o artista sem data válida', () => {
    expect(subtituloDoAlbum(album({ releaseDate: null }))).toBe('Artista Alfa');
    expect(subtituloDoAlbum(album({ releaseDate: 'x' }))).toBe('Artista Alfa');
  });

  it('usa só o ano quando não há artista', () => {
    expect(subtituloDoAlbum(album({ subtitle: null }))).toBe('2019');
    expect(subtituloDoAlbum(album({ subtitle: null, releaseDate: null }))).toBeNull();
  });
});
