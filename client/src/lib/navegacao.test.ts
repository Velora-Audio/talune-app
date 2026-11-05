import { describe, expect, it } from 'vitest';
import { secoesVisiveis } from './navegacao';

describe('secoesVisiveis', () => {
  it('mostra principal e colecao quando logada', () => {
    const secoes = secoesVisiveis(true);

    expect(secoes.principal.length).toBeGreaterThan(0);
    expect(secoes.colecao.length).toBeGreaterThan(0);
  });

  it('esconde a colecao quando deslogada', () => {
    const secoes = secoesVisiveis(false);

    expect(secoes.colecao).toEqual([]);
  });

  it('mantem o principal identico nos dois estados', () => {
    expect(secoesVisiveis(false).principal).toEqual(secoesVisiveis(true).principal);
  });
});
