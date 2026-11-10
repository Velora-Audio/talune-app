import { describe, expect, it } from 'vitest';
import {
  alternarEscopo,
  ESCOPOS_BUSCA,
  escopoValido,
  estadoEscopoBusca,
  proximoEscopo,
  rotuloDoEscopo,
} from './escopoBusca.svelte';

describe('escopo da busca', () => {
  it('oferece catálogo e biblioteca, com o catálogo primeiro', () => {
    expect(ESCOPOS_BUSCA.map((opcao) => opcao.id)).toEqual(['catalog', 'library']);
    expect(ESCOPOS_BUSCA.map((opcao) => opcao.rotulo)).toEqual(['Tudo', 'Minha biblioteca']);
  });

  it('rotula os dois escopos e cai no catálogo sem inventar nome', () => {
    expect(rotuloDoEscopo('catalog')).toBe('Tudo');
    expect(rotuloDoEscopo('library')).toBe('Minha biblioteca');
  });

  it('só aceita escopo do contrato; resto cai no catálogo', () => {
    expect(escopoValido('library')).toBe('library');
    expect(escopoValido('catalog')).toBe('catalog');
    expect(escopoValido('tudo')).toBe('catalog');
    expect(escopoValido(null)).toBe('catalog');
    expect(escopoValido('')).toBe('catalog');
  });

  it('alterna entre catálogo e biblioteca nos dois sentidos', () => {
    expect(proximoEscopo('catalog')).toBe('library');
    expect(proximoEscopo('library')).toBe('catalog');
  });

  it('o estado compartilhado começa no catálogo e alterna de verdade', () => {
    estadoEscopoBusca.atual = 'catalog';

    expect(alternarEscopo()).toBe('library');
    expect(estadoEscopoBusca.atual).toBe('library');
    expect(alternarEscopo()).toBe('catalog');
    expect(estadoEscopoBusca.atual).toBe('catalog');
  });
});
