import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import {
  anoDoLancamento,
  formatarDataLancamento,
  mesclarItens,
  rotuloDoTotal,
  secaoLancamento,
  tituloDaSecao,
} from './discografia';
import type { CatalogDetailItem, CatalogDetailSection } from './ipc/types';

function item(id: string, releaseDate: string | null = null): CatalogDetailItem {
  return {
    type: 'album',
    id,
    title: `Item ${id}`,
    subtitle: null,
    imageId: null,
    quality: null,
    durationMs: null,
    trackNumber: null,
    volumeNumber: null,
    releaseDate,
    itemCount: null,
    explicit: null,
    available: true,
    artistId: null,
    albumId: null,
    description: null,
  };
}

function secao(id: string, itens: CatalogDetailItem[], kind = id): CatalogDetailSection {
  return {
    id,
    kind,
    title: id,
    subtitle: null,
    layout: 'grid',
    items: itens,
    nextCursor: null,
    total: itens.length,
    requiresSession: false,
  };
}

describe('discografia do artista', () => {
  it('monta o título a partir da seção e do artista', () => {
    expect(tituloDaSecao('albums', 'Álbuns', 'Trivium')).toBe('Álbuns de Trivium');
    expect(tituloDaSecao('singles', 'Singles e EPs', 'Trivium')).toBe(
      'Singles e EPs de Trivium',
    );
    expect(tituloDaSecao('compilations', 'Coletâneas', 'Trivium')).toBe(
      'Coletâneas de Trivium',
    );
    expect(tituloDaSecao('top_tracks', 'Mais tocadas', 'Trivium')).toBe(
      'Músicas mais populares de Trivium',
    );
    expect(tituloDaSecao('desconhecida', 'Raridades', 'Trivium')).toBe(
      'Raridades de Trivium',
    );
  });

  it('rotula o total no singular e no plural', () => {
    expect(rotuloDoTotal('albums', 273)).toBe('273 álbuns');
    expect(rotuloDoTotal('albums', 1)).toBe('1 álbum');
    expect(rotuloDoTotal('singles', 28)).toBe('28 singles e EPs');
    expect(rotuloDoTotal('compilations', 47)).toBe('47 coletâneas');
    expect(rotuloDoTotal('top_tracks', 1)).toBe('1 música');
    expect(rotuloDoTotal('albums', null)).toBeNull();
    expect(rotuloDoTotal('albums', -1)).toBeNull();
  });

  it('mescla páginas sem repetir id e mantém a ordem do core', () => {
    const atuais = [item('a'), item('b')];
    const novos = [item('b'), item('c'), item('c'), item('d')];

    expect(mesclarItens(atuais, novos).map((atual) => atual.id)).toEqual([
      'a',
      'b',
      'c',
      'd',
    ]);
  });

  it('usa a presença da seção latest_release do core, sem regra de data', () => {
    const antigo = item('al-1', '2019-01-01');
    const secoes = [
      secao('latest_release', [antigo]),
      secao('albums', [item('al-2', '2026-11-01')]),
    ];

    expect(secaoLancamento(secoes)?.id).toBe('al-1');
  });

  it('não destaca nada quando o core não emite latest_release', () => {
    const secoes = [
      secao('albums', [item('al-2', '2026-11-01')]),
      secao('singles', [item('sg-1', '2026-10-20')]),
    ];

    expect(secaoLancamento(secoes)).toBeNull();
    expect(secaoLancamento([])).toBeNull();
  });

  it('não mantém janela própria de lançamento recente no cliente', () => {
    const fonte = readFileSync(new URL('./discografia.ts', import.meta.url), 'utf8');

    expect(fonte).not.toContain('lancamentoRecente');
    expect(fonte).not.toContain('estaNosUltimosDias');
    expect(fonte).not.toContain('90');
  });

  it('extrai o ano da data do lançamento', () => {
    expect(anoDoLancamento('2026-09-05')).toBe('2026');
    expect(anoDoLancamento('2026-02-30')).toBeNull();
    expect(anoDoLancamento(null)).toBeNull();
  });

  it('formata a data do item para o texto do destaque', () => {
    expect(formatarDataLancamento('2026-09-05')).toBe('5 de setembro de 2026');
    expect(formatarDataLancamento('2026-02-30')).toBeNull();
    expect(formatarDataLancamento(null)).toBeNull();
  });
});
