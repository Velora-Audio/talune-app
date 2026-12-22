import { describe, expect, it } from 'vitest';
import { iniciaisDe } from './iniciais';

describe('iniciaisDe', () => {
  it('usa a primeira e a última palavra', () => {
    expect(iniciaisDe('Íris Cobalto')).toBe('ÍC');
    expect(iniciaisDe('The Black Keys')).toBe('TK');
  });

  it('nome de uma palavra rende uma letra', () => {
    expect(iniciaisDe('Radiohead')).toBe('R');
  });

  it('ignora pontuação à frente da palavra e põe em maiúsculas', () => {
    expect(iniciaisDe('  (sandy) & junior ')).toBe('SJ');
    expect(iniciaisDe('émile')).toBe('É');
  });

  it('sem letra ou número devolve vazio', () => {
    expect(iniciaisDe('')).toBe('');
    expect(iniciaisDe('   ')).toBe('');
    expect(iniciaisDe('--- ...')).toBe('');
    expect(iniciaisDe(null)).toBe('');
    expect(iniciaisDe(undefined)).toBe('');
  });
});
