import { describe, expect, it } from 'vitest';
import { estadoCaixa } from './estadoCaixa';

describe('estadoCaixa', () => {
  it('fica idle sem faixa, mesmo se o flag de tocando vier ligado', () => {
    expect(estadoCaixa(true, '')).toBe('idle');
  });

  it('fica idle com faixa parada', () => {
    expect(estadoCaixa(false, 'faixa')).toBe('idle');
  });

  it('fica playing só com faixa e tocando', () => {
    expect(estadoCaixa(true, 'faixa')).toBe('playing');
  });
});
