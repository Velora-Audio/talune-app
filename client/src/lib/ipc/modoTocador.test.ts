import { afterEach, describe, expect, it, vi } from 'vitest';
import { ehFlutuante, ModoTocador, modoTocador, VARIANTES_TOCADOR } from './modoTocador.svelte';

function armazemFalso(inicial: Record<string, string> = {}) {
  const dados = new Map(Object.entries(inicial));
  return {
    dados,
    getItem: (chave: string) => dados.get(chave) ?? null,
    setItem: (chave: string, valor: string) => {
      dados.set(chave, valor);
    },
    removeItem: (chave: string) => {
      dados.delete(chave);
    },
    clear: () => {
      dados.clear();
    },
    key: (indice: number) => [...dados.keys()][indice] ?? null,
    get length() {
      return dados.size;
    },
  };
}

afterEach(() => {
  vi.unstubAllGlobals();
});

describe('modo do tocador', () => {
  it('lista as duas variantes com compacta como padrão', () => {
    expect(VARIANTES_TOCADOR).toEqual(['completa', 'compacta']);
    expect(new ModoTocador().variante).toBe('compacta');
  });

  it('lê a variante gravada no armazenamento', () => {
    vi.stubGlobal('localStorage', { getItem: () => 'completa', setItem: () => {} });

    expect(new ModoTocador().variante).toBe('completa');
  });

  it('aposenta a variante sobreposta gravada e volta ao padrão', () => {
    vi.stubGlobal('localStorage', { getItem: () => 'sobreposta', setItem: () => {} });

    expect(new ModoTocador().variante).toBe('compacta');
  });

  it('descarta valor gravado desconhecido e volta ao padrão', () => {
    vi.stubGlobal('localStorage', { getItem: () => 'gigante', setItem: () => {} });

    expect(new ModoTocador().variante).toBe('compacta');
  });

  it('definir troca a variante e grava a escolha', () => {
    const armazem = armazemFalso();
    vi.stubGlobal('localStorage', armazem);
    const modo = new ModoTocador();

    modo.definir('compacta');

    expect(modo.variante).toBe('compacta');
    expect([...armazem.dados.values()]).toEqual(['compacta']);
  });

  it('sem armazenamento mantém a escolha em memória', () => {
    vi.stubGlobal('localStorage', undefined);
    const modo = new ModoTocador();

    modo.definir('compacta');

    expect(modo.variante).toBe('compacta');
  });

  it('sobrevive a armazenamento que lança', () => {
    vi.stubGlobal('localStorage', {
      getItem: () => {
        throw new Error('bloqueado');
      },
      setItem: () => {
        throw new Error('sem cota');
      },
    });
    const modo = new ModoTocador();

    expect(modo.variante).toBe('compacta');
    expect(() => modo.definir('compacta')).not.toThrow();
    expect(modo.variante).toBe('compacta');
  });

  it('separa as variantes flutuantes da compacta', () => {
    expect(ehFlutuante('completa')).toBe(true);
    expect(ehFlutuante('compacta')).toBe(false);
  });

  it('expõe um único modo para o app', () => {
    expect(modoTocador).toBeInstanceOf(ModoTocador);
    expect(VARIANTES_TOCADOR).toContain(modoTocador.variante);
  });
});
