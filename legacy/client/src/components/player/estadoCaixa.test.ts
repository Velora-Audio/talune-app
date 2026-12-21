import { describe, expect, it } from 'vitest';
import { estadoCaixa } from './estadoCaixa';

describe('estadoCaixa', () => {
  it('fica idle só quando não há faixa', () => {
    expect(estadoCaixa('')).toBe('idle');
  });

  it('mantém a caixa cheia com a faixa pausada', () => {
    expect(estadoCaixa('faixa')).toBe('playing');
  });
});
