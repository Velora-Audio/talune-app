import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import type { LibraryItem, LibraryRecentAlbumEntry } from '../lib/ipc/types';
import { faixasDoAlbumRecente, origemDoAlbumRecente } from './LibraryRecenteAlbum.svelte';

const fonte = readFileSync(new URL('./LibraryRecenteAlbum.svelte', import.meta.url), 'utf8');

function faixa(id: string): LibraryItem {
  return {
    type: 'track',
    id,
    title: `Faixa ${id}`,
    subtitle: 'Íris Cobalto',
    imageId: 'alb/1',
    durationMs: 200_000,
    explicit: false,
    quality: null,
    qualityTier: null,
    releaseDate: null,
    itemCount: null,
    trackNumber: Number(id),
    volumeNumber: 1,
    artistId: 'artista-1',
    albumId: 'album-1',
  };
}

const entrada: LibraryRecentAlbumEntry = {
  album: { ...faixa('0'), type: 'album', id: 'album-1', title: 'Maré de Vidro' },
  albumSaved: false,
  addedAt: 1_760_000_000_000,
  tracks: [faixa('2'), faixa('1')],
};

describe('detalhe de álbum só com faixas curtidas', () => {
  it('usa somente as faixas da entrada, já na ordem do disco', () => {
    expect(faixasDoAlbumRecente(entrada).map((faixa) => faixa.id)).toEqual(['2', '1']);
    expect(faixasDoAlbumRecente({ ...entrada, tracks: undefined })).toEqual([]);
  });

  it('cria origem tipada de álbum com os dados do cabeçalho', () => {
    expect(origemDoAlbumRecente(entrada)).toEqual({
      kind: 'album',
      title: 'Maré de Vidro',
      itemType: 'album',
      itemId: 'album-1',
    });
  });

  it('busca o cabeçalho pelo catálogo e não mistura as faixas do álbum completo', () => {
    expect(fonte).toContain('catalogAlbum(albumId)');
    expect(fonte).toContain('colecao.buscarEntrada(albumId)');
    expect(fonte).toContain('faixasDoAlbumRecente(entrada)');
    expect(fonte).not.toContain('coletarFaixas');
    expect(fonte).not.toContain('secaoFaixas');
    expect(fonte).toContain('favorita={true}');
  });

  it('toca a faixa e o conjunto com origem tipada, sem filtrar a lista', () => {
    expect(fonte).toContain('tocador.tocarLista(');
    expect(fonte).toContain('origemDoAlbumRecente(atual)');
    expect(fonte).not.toContain('.filter(');
    expect(fonte).not.toContain('catalogPlaylist');
  });
});
