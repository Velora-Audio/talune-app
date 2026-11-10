import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import type { LibraryItem, LibraryRecentAlbumEntry } from '../lib/ipc/types';
import { RecentesAlbum } from '../lib/recentesAlbum.svelte';
import LibraryRecentes, {
  itemDoRecente,
  rotaDoAlbumRecente,
  rotuloDoAlbumRecente,
} from './LibraryRecentes.svelte';

const fonte = readFileSync(new URL('./LibraryRecentes.svelte', import.meta.url), 'utf8');

function item(extra: Partial<LibraryItem> = {}): LibraryItem {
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

function entrada(albumSaved: boolean, tracks?: LibraryItem[]): LibraryRecentAlbumEntry {
  return {
    album: item(),
    albumSaved,
    addedAt: 1_760_000_000_000,
    tracks,
  };
}

describe('cartão de adição recente', () => {
  it('mapeia o álbum do contrato sem inventar campo', () => {
    expect(itemDoRecente(item())).toEqual({
      id: 'album-1',
      titulo: 'Álbum Um',
      subtitulo: 'Artista Alfa',
      imagemId: 'alb/1',
      tipo: 'album',
      tier: 'lossless',
      artistaId: 'artista-1',
      albumId: null,
      explicito: false,
    });
  });

  it('abre álbum salvo no detalhe completo e parcial na rota de curtidas', () => {
    expect(rotaDoAlbumRecente(entrada(true))).toBe('/detail/album-1?tipo=album');
    expect(rotaDoAlbumRecente(entrada(false, [item({ type: 'track', id: 'faixa-1' })]))).toBe(
      '/library/recentes/album-1',
    );
  });

  it('escapa o id do álbum na rota', () => {
    expect(rotaDoAlbumRecente(entrada(false, []))).toBe('/library/recentes/album-1');
    expect(rotaDoAlbumRecente({ ...entrada(true), album: item({ id: 'a/b' }) })).toBe(
      '/detail/a%2Fb?tipo=album',
    );
  });

  it('usa o estado do álbum e a contagem das faixas no selo', () => {
    expect(rotuloDoAlbumRecente(entrada(true))).toBe('Álbum salvo');
    expect(rotuloDoAlbumRecente(entrada(false, [item({ type: 'track' })]))).toBe(
      '1 faixa curtida',
    );
    expect(
      rotuloDoAlbumRecente(
        entrada(false, [item({ type: 'track', id: '1' }), item({ type: 'track', id: '2' })]),
      ),
    ).toBe('2 faixas curtidas');
  });
});

describe('tela de adições recentes', () => {
  it('renderiza uma única grade de álbuns em carregamento', () => {
    const colecao = new RecentesAlbum({ listar: async () => ({ items: [], total: 0 }) });
    colecao.carregando = true;
    const { body } = render(LibraryRecentes, { props: { colecao } });

    expect(body).toContain('>Adições recentes<');
    expect(body).toContain('href="#/library"');
    expect(body).toContain('Carregando álbuns…');
    expect(body).not.toContain('Carregando Músicas…');
  });

  it('usa uma única consulta de álbuns, sem seções por tipo', () => {
    expect(fonte).toContain('colecao.carregarPrimeira()');
    expect(fonte).not.toContain('libraryQuery');
    expect(fonte).not.toContain('SECOES_RECENTES');
    expect(fonte).not.toContain('LinhaFaixa');
    expect(fonte).toContain('tipo="album"');
    expect(fonte).toContain('rotuloDoAlbumRecente');
    expect(fonte).toContain('colecao.carregarMais()');
  });

  it('não usa HTML cru nem dado simulado', () => {
    expect(fonte).not.toContain('{@html}');
    expect(fonte).not.toContain('fake');
  });
});
