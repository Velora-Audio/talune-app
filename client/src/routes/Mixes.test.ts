import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import type { CatalogDetailItem, CatalogDetailPage } from '../lib/ipc/types';
import {
  descreverErroMixes,
  mesclarMixes,
  rotaDoMix,
  secoesDeMixes,
} from './Mixes.svelte';

const fonte = readFileSync(new URL('./Mixes.svelte', import.meta.url), 'utf8');

function item(extra: Partial<CatalogDetailItem> = {}): CatalogDetailItem {
  return {
    type: 'playlist',
    id: 'mix-0001',
    title: 'Meu Mix 1',
    subtitle: 'Artista Alfa, Artista Beta',
    imageId: 't:00112233445566778899aabbccddeeff',
    quality: null,
    qualityTier: null,
    durationMs: null,
    trackNumber: null,
    volumeNumber: null,
    releaseDate: null,
    itemCount: null,
    explicit: false,
    available: true,
    artistId: null,
    albumId: null,
    description: null,
    ...extra,
  };
}

function pagina(): CatalogDetailPage {
  return {
    item: null,
    sections: [
      {
        id: 'mod-my-mixes',
        kind: 'mix_list',
        title: 'Seus mixes',
        subtitle: null,
        layout: 'grid',
        items: [item(), item({ id: 'mix-0002', title: 'Meu Mix 2' })],
        nextCursor: 'cur-mixes-2',
        total: 2,
        requiresSession: false,
      },
    ],
    audience: 'user',
    country: 'BR',
    locale: 'pt-BR',
    images: null,
  };
}

describe('helpers de mixes', () => {
  it('abre o mix no detalhe de playlist existente', () => {
    expect(rotaDoMix('mix-0001')).toBe('/detail/mix-0001?tipo=playlist');
  });

  it('mapeia as secoes do contrato na ordem devolvida sem filtrar', () => {
    const secoes = secoesDeMixes(pagina());

    expect(secoes).toHaveLength(1);
    expect(secoes[0]?.id).toBe('mod-my-mixes');
    expect(secoes[0]?.titulo).toBe('Seus mixes');
    expect(secoes[0]?.itens).toHaveLength(2);
    expect(secoes[0]?.cursor).toBe('cur-mixes-2');
    expect(secoes[0]?.total).toBe(2);
  });

  it('mescla a continuacao sem duplicar o que ja esta na grade', () => {
    const atuais = [item(), item({ id: 'mix-0002', title: 'Meu Mix 2' })];
    const novos = [item({ id: 'mix-0002', title: 'Meu Mix 2' }), item({ id: 'mix-0003', title: 'Meu Mix 3' })];

    expect(mesclarMixes(atuais, novos).map((mix) => mix.id)).toEqual([
      'mix-0001',
      'mix-0002',
      'mix-0003',
    ]);
  });

  it('usa a mensagem do erro do shell quando existe', () => {
    expect(descreverErroMixes({ message: 'sessao necessaria' })).toBe('sessao necessaria');
    expect(descreverErroMixes(null)).toContain('mix');
  });
});

describe('tela de mixes', () => {
  it('pede collection_mixes com limite e continua pelo cursor opaco', () => {
    expect(fonte).toContain('collectionMixes({ limit: LIMITE');
    expect(fonte).toContain('collectionMixes({ cursor })');
    expect(fonte).toContain('nextCursor');
  });

  it('mostra grade de playlist com esqueleto, falha e vazio', () => {
    expect(fonte).toContain('Esqueleto');
    expect(fonte).toContain('Falha');
    expect(fonte).toContain('Vazio');
    expect(fonte).toContain('tipo="playlist"');
    expect(fonte).toContain('carregar-mais');
  });

  it('abre o detalhe existente e toca pela fila existente', () => {
    expect(fonte).toContain('?tipo=playlist');
    expect(fonte).toContain('catalogPlaylist');
    expect(fonte).toContain('tocarLista');
  });

  it('não mostra título nem descrição da página, só o h1 invisível com a chave de foco', () => {
    expect(fonte).toContain(
      'mixes.titulo',
    );
    expect(fonte).not.toContain('Mixes pessoais e favoritos');
    expect(fonte).not.toContain('class="descricao"');
    expect(fonte).not.toContain('class="titulos"');
  });

  it('usa capa pelo esquema local sem inventar url', () => {
    expect(fonte).toContain('images={imagens}');
    expect(fonte).toContain('imagemId={item.imageId}');
    expect(fonte).not.toContain('{@html}');
  });

  it('sem sessão mostra o convite de login, sem falha técnica', () => {
    expect(fonte).toContain('exigeLogin');
    expect(fonte).toContain('mixes.convite.titulo');
    expect(fonte).toContain('href="#/auth"');
  });
});
