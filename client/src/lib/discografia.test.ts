import { describe, expect, it } from 'vitest';
import {
  estaNosUltimosDias,
  formatarDataLancamento,
  lancamentoRecente,
  mesclarItens,
  rotuloDoTotal,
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
  };
}

function secao(id: string, itens: CatalogDetailItem[]): CatalogDetailSection {
  return {
    id,
    kind: id,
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

  it('aplica a janela de 90 dias sem contar data futura nem inválida', () => {
    const hoje = new Date(2026, 10, 9);

    expect(estaNosUltimosDias('2026-08-11', 90, hoje)).toBe(true);
    expect(estaNosUltimosDias('2026-08-10', 90, hoje)).toBe(false);
    expect(estaNosUltimosDias('2026-11-10', 90, hoje)).toBe(false);
    expect(estaNosUltimosDias('2026-02-30', 90, hoje)).toBe(false);
    expect(estaNosUltimosDias(null, 90, hoje)).toBe(false);
  });

  it('destaca o lançamento mais novo entre álbuns e singles', () => {
    const hoje = new Date(2026, 10, 9);
    const secoes = [
      secao('top_tracks', [item('t1', '2026-11-01')]),
      secao('albums', [item('al-1', '2026-09-01'), item('al-2', '2025-01-01')]),
      secao('singles', [item('sg-1', '2026-10-20')]),
      secao('compilations', [item('cp-1', '2026-11-08')]),
    ];

    expect(lancamentoRecente(secoes, hoje)?.id).toBe('sg-1');
  });

  it('não destaca lançamento fora da janela ou sem data', () => {
    const hoje = new Date(2026, 10, 9);

    expect(
      lancamentoRecente([secao('albums', [item('al-1', '2026-01-01')])], hoje),
    ).toBeNull();
    expect(lancamentoRecente([secao('albums', [item('al-1')])], hoje)).toBeNull();
    expect(lancamentoRecente([], hoje)).toBeNull();
  });

  it('formata a data do item para o texto do destaque', () => {
    expect(formatarDataLancamento('2026-09-05')).toBe('5 de setembro de 2026');
    expect(formatarDataLancamento('2026-02-30')).toBeNull();
    expect(formatarDataLancamento(null)).toBeNull();
  });
});
