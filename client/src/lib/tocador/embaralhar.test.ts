import { describe, expect, it } from 'vitest';

import { embaralharOrdem } from './embaralhar';

describe('embaralharOrdem', () => {
  it('mantém todos os itens sem repetir nem perder', () => {
    const ordem = embaralharOrdem(['a', 'b', 'c', 'd', 'e'], () => 0.3);

    expect([...ordem].sort()).toEqual(['a', 'b', 'c', 'd', 'e']);
  });

  it('não altera o array original', () => {
    const itens = ['a', 'b', 'c'];

    embaralharOrdem(itens, () => 0.9);

    expect(itens).toEqual(['a', 'b', 'c']);
  });

  it('com sorteio zero move o primeiro para o fim', () => {
    expect(embaralharOrdem(['a', 'b', 'c'], () => 0)).toEqual(['b', 'c', 'a']);
  });

  it('lista vazia continua vazia', () => {
    expect(embaralharOrdem([], () => 0.5)).toEqual([]);
  });
});
