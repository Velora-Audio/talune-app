import { beforeEach, describe, expect, it, vi } from 'vitest';
import {
  BarraLateral,
  alternarPin,
  aplicarOrdemSecoes,
  lerOrdemSecoes,
  moverNaOrdem,
} from './barraLateral.svelte';

function armazemMemoria(): Storage {
  const mapa = new Map<string, string>();
  return {
    getItem: (chave: string) => mapa.get(chave) ?? null,
    setItem: (chave: string, valor: string) => {
      mapa.set(chave, valor);
    },
    removeItem: (chave: string) => {
      mapa.delete(chave);
    },
    clear: () => mapa.clear(),
    key: () => null,
    length: 0,
  } as Storage;
}

beforeEach(() => {
  vi.unstubAllGlobals();
  vi.stubGlobal('localStorage', armazemMemoria());
});

describe('pins e ordem das seções', () => {
  it('começa sem pins nem ordem própria', () => {
    expect(lerOrdemSecoes('ana')).toEqual({ pins: [], ordem: [], pastasAbertas: [] });
  });

  it('fixados sobem para o topo na ordem fixada', () => {
    const itens = [{ id: 'a' }, { id: 'b' }, { id: 'c' }];

    expect(aplicarOrdemSecoes(itens, ['c', 'a'], []).map((item) => item.id)).toEqual([
      'c',
      'a',
      'b',
    ]);
  });

  it('ordem manual vale para os não fixados e ignora ids mortos', () => {
    const itens = [{ id: 'a' }, { id: 'b' }, { id: 'c' }];

    expect(aplicarOrdemSecoes(itens, [], ['c', 'morta', 'a']).map((item) => item.id)).toEqual([
      'c',
      'a',
      'b',
    ]);
  });

  it('alternarPin liga e desliga sem duplicar', () => {
    expect(alternarPin([], 'a')).toEqual(['a']);
    expect(alternarPin(['a'], 'a')).toEqual([]);
    expect(alternarPin(['a'], 'b')).toEqual(['a', 'b']);
  });

  it('moverNaOrdem sobe e desce com trava nas pontas', () => {
    expect(moverNaOrdem(['a', 'b', 'c'], 'b', -1)).toEqual(['b', 'a', 'c']);
    expect(moverNaOrdem(['a', 'b', 'c'], 'b', 1)).toEqual(['a', 'c', 'b']);
    expect(moverNaOrdem(['a', 'b'], 'a', -1)).toEqual(['a', 'b']);
    expect(moverNaOrdem(['a', 'b'], 'b', 1)).toEqual(['a', 'b']);
    expect(moverNaOrdem([], 'a', 1)).toEqual(['a']);
  });
});

describe('BarraLateral por conta', () => {
  it('persiste pins e ordem separados por conta', () => {
    const barra = new BarraLateral();
    barra.definirConta('ana');
    barra.alternarPin('faixas');
    barra.moverSecao('faixas', 1);

    expect(lerOrdemSecoes('ana').pins).toEqual(['faixas']);
    expect(lerOrdemSecoes('bia')).toEqual({ pins: [], ordem: [], pastasAbertas: [] });

    barra.definirConta('bia');
    expect(barra.pins).toEqual([]);
    barra.definirConta('ana');
    expect(barra.pins).toEqual(['faixas']);
  });

  it('pastas abertas persistem por conta', () => {
    const barra = new BarraLateral();
    barra.definirConta('ana');
    barra.alternarPasta('p1');

    expect(barra.pastasAbertas).toEqual(['p1']);
    barra.definirConta('bia');
    expect(barra.pastasAbertas).toEqual([]);
    barra.definirConta('ana');
    expect(barra.pastasAbertas).toEqual(['p1']);
  });

  it('sem armazém não quebra nem perde o estado da sessão', () => {
    vi.stubGlobal('localStorage', undefined);
    const barra = new BarraLateral();
    barra.definirConta('ana');
    barra.alternarPin('faixas');

    expect(barra.pins).toEqual(['faixas']);
  });
});
