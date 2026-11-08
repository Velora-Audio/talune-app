import { describe, expect, it } from 'vitest';
import { derivarTier, formatarAno, formatarDuracaoTotal, formatarRotuloQualidade } from './CabecalhoAlbum.svelte';

describe('CabecalhoAlbum helpers', () => {
  it('formata ano a partir de data ISO ou string', () => {
    expect(formatarAno('2026-03-15')).toBe('2026');
    expect(formatarAno('2024')).toBe('2024');
    expect(formatarAno(null)).toBeNull();
    expect(formatarAno('')).toBeNull();
  });

  it('formata duração total em minutos ou horas', () => {
    expect(formatarDuracaoTotal(180000)).toBe('3 min');
    expect(formatarDuracaoTotal(3660000)).toBe('1 h 1 min');
    expect(formatarDuracaoTotal(0)).toBeNull();
    expect(formatarDuracaoTotal(null)).toBeNull();
  });

  it('deriva o tier de qualidade corretamente', () => {
    expect(derivarTier('HI_RES')).toBe('hi_res');
    expect(derivarTier('MAX')).toBe('hi_res');
    expect(derivarTier('24-BIT 96KHZ FLAC')).toBe('hi_res');
    expect(derivarTier('LOSSLESS')).toBe('lossless');
    expect(derivarTier('LOW')).toBe('lossy');
    expect(derivarTier(null)).toBeNull();
  });

  it('formata o rótulo de qualidade exibindo MAX só para HiRes', () => {
    expect(formatarRotuloQualidade('HI_RES_LOSSLESS')).toBe('MAX');
    expect(formatarRotuloQualidade('HIRES_LOSSLESS')).toBe('MAX');
    expect(formatarRotuloQualidade('HI_RES')).toBe('MAX');
    expect(formatarRotuloQualidade('MAX')).toBe('MAX');
    expect(formatarRotuloQualidade('24-BIT 96KHZ FLAC')).toBe('MAX');
    expect(formatarRotuloQualidade('LOSSLESS')).toBeNull();
    expect(formatarRotuloQualidade('FLAC')).toBeNull();
    expect(formatarRotuloQualidade('LOW')).toBeNull();
    expect(formatarRotuloQualidade(null)).toBeNull();
  });
});
