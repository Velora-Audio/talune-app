import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import type {
  CatalogAlbumCredits,
  CatalogAlbumReview,
  CatalogArtistBio,
  CatalogDetailItem,
  CatalogDetailPage,
} from '../lib/ipc/types';
import Creditos, { type CreditosInicial } from './Creditos.svelte';

const fonte = readFileSync(new URL('./Creditos.svelte', import.meta.url), 'utf8');

function item(): CatalogDetailItem {
  return {
    type: 'album',
    id: 'alb-7',
    title: 'Maré de Vidro',
    subtitle: 'Íris Cobalto',
    imageId: 'ab/cd',
    quality: 'LOSSLESS',
    qualityTier: 'lossless',
    durationMs: 2400000,
    trackNumber: null,
    volumeNumber: null,
    releaseDate: '2024-05-01',
    itemCount: 12,
    explicit: false,
    available: true,
    artistId: 'art-3',
    albumId: 'alb-7',
    description: 'Um mergulho costeiro.',
  };
}

function pagina(): CatalogDetailPage {
  return { item: item(), sections: [], audience: null, country: null, locale: null, images: null };
}

function credits(): CatalogAlbumCredits {
  return {
    review: null,
    roles: [
      { role: 'Main Artist', contributors: [{ name: 'Íris Cobalto', artistId: 'art-3' }] },
      { role: 'Producer', contributors: [{ name: 'Téo Vento', artistId: null }] },
    ],
  };
}

function review(): CatalogAlbumReview {
  return { source: 'TiVo', text: 'Um mergulho fictício em guitarras costeiras.' };
}

function bio(): CatalogArtistBio {
  return { source: 'TiVo', text: 'Uma voz fictícia do litoral.' };
}

function inicial(parcial: Partial<CreditosInicial> = {}): CreditosInicial {
  return { pagina: pagina(), credits: credits(), review: review(), bio: bio(), ...parcial };
}

function tela(parcial: Record<string, unknown> = {}) {
  return render(Creditos, { props: { params: { albumId: 'alb-7' }, ...parcial } });
}

describe('Creditos', () => {
  it('herói com capa e título mais abas Créditos/Informação', () => {
    const { body } = tela({ inicial: inicial() });

    expect(body).toContain('>Maré de Vidro<');
    expect(body).toContain('role="tablist"');
    expect(body).toContain('Créditos');
    expect(body).toContain('Informação');
    expect(body).toContain('Um mergulho fictício em guitarras costeiras.');
  });

  it('sem resenha cai na Info com os créditos gerais', () => {
    const { body } = tela({ inicial: inicial({ review: null }) });

    expect(body).toContain('Main Artist');
    expect(body).toContain('Íris Cobalto');
    expect(body).toContain('Téo Vento');
    expect(body).toContain('Uma voz fictícia do litoral.');
    expect(body).not.toContain('Um mergulho fictício');
    expect(fonte).toContain('creditos.sem-review');
  });

  it('Info tem 752px, cartões em 3 colunas e papéis em caps', () => {
    expect(fonte).toContain('752px');
    expect(fonte).toContain('token-pendente:');
    expect(fonte).toContain('repeat(3,');
    expect(fonte).toContain('var(--tl-type-eyebrow-size)');
    expect(fonte).toContain('uppercase');
  });

  it('sem dados mostra o esqueleto; falha com retry pede tudo ao core', () => {
    expect(tela().body).toContain('Carregando créditos…');
    expect(fonte).toContain('catalogAlbum(');
    expect(fonte).toContain('catalogAlbumCredits(');
    expect(fonte).toContain('catalogAlbumReview(');
    expect(fonte).toContain('catalogArtistBio(');
    expect(fonte).toContain('creditos.erro');
    expect(fonte).toContain('<Falha');
    expect(fonte).toContain('aoTentarDeNovo');
  });
});
