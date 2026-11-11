import { describe, expect, it } from 'vitest';
import { ESCOPOS_BUSCA, escopoValido, rotuloDoEscopo } from './escopoBusca.svelte';

describe('escopo da busca', () => {
  it('oferece catálogo e biblioteca, com o catálogo primeiro', () => {
    expect(ESCOPOS_BUSCA.map((opcao) => opcao.id)).toEqual(['catalog', 'library']);
    expect(ESCOPOS_BUSCA.map((opcao) => opcao.rotulo)).toEqual(['Catálogo', 'Minha biblioteca']);
  });

  it('rotula os dois escopos e cai no catálogo sem inventar nome', () => {
    expect(rotuloDoEscopo('catalog')).toBe('Catálogo');
    expect(rotuloDoEscopo('library')).toBe('Minha biblioteca');
  });

  it('só aceita escopo do contrato; resto cai no catálogo', () => {
    expect(escopoValido('library')).toBe('library');
    expect(escopoValido('catalog')).toBe('catalog');
    expect(escopoValido('tudo')).toBe('catalog');
    expect(escopoValido(null)).toBe('catalog');
    expect(escopoValido('')).toBe('catalog');
  });
});
