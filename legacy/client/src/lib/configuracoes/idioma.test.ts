import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('../i18n/idioma.svelte', async (importOriginal) => {
  const real = await importOriginal<typeof import('../i18n/idioma.svelte')>();
  return real;
});

import {
  OPCOES_IDIOMA,
  definirPreferenciaIdioma,
  ehPreferenciaIdioma,
  lerPreferenciaIdioma,
  preferenciaEfetiva,
} from './idioma';
import { idiomaAtual } from '../i18n/idioma.svelte';

const CHAVE = 'talune.idioma';

function armazemFalso(valores: Record<string, string> = {}): Storage {
  const dados = new Map(Object.entries(valores));
  return {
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
  } as Storage;
}

let armazem: Storage;

beforeEach(() => {
  armazem = armazemFalso();
  vi.stubGlobal('localStorage', armazem);
});

afterEach(() => {
  vi.unstubAllGlobals();
  idiomaAtual.definir('pt-BR');
  try {
    globalThis.localStorage?.removeItem(CHAVE);
  } catch {
    return;
  }
});

describe('preferência de idioma', () => {
  it('oferece sistema seguido dos idiomas do contrato', () => {
    expect(OPCOES_IDIOMA).toEqual(['sistema', 'pt-BR', 'en', 'es']);
  });

  it('nasce no sistema quando nada foi gravado', () => {
    expect(lerPreferenciaIdioma()).toBe('sistema');
  });

  it('lê a preferência gravada válida', () => {
    armazem.setItem(CHAVE, 'es');

    expect(lerPreferenciaIdioma()).toBe('es');
  });

  it('descarta preferência gravada inválida', () => {
    armazem.setItem(CHAVE, 'fr');

    expect(lerPreferenciaIdioma()).toBe('sistema');
  });

  it('valida apenas os valores do catálogo', () => {
    expect(ehPreferenciaIdioma('en')).toBe(true);
    expect(ehPreferenciaIdioma('sistema')).toBe(true);
    expect(ehPreferenciaIdioma('fr')).toBe(false);
    expect(ehPreferenciaIdioma(null)).toBe(false);
  });

  it('escolher aplica na hora e persiste em localStorage', () => {
    definirPreferenciaIdioma('en');

    expect(idiomaAtual.atual).toBe('en');
    expect(armazem.getItem(CHAVE)).toBe('en');
    expect(lerPreferenciaIdioma()).toBe('en');
  });

  it('voltar ao sistema re-resolve pelo navegador', () => {
    armazem.setItem(CHAVE, 'en');
    definirPreferenciaIdioma('sistema');

    expect(idiomaAtual.atual).toBe('pt-BR');
    expect(armazem.getItem(CHAVE)).toBe('sistema');
  });

  it('ignora valor fora do catálogo', () => {
    definirPreferenciaIdioma('fr');

    expect(idiomaAtual.atual).toBe('pt-BR');
    expect(armazem.getItem(CHAVE)).toBeNull();
  });

  it('a preferência efetiva resolve sistema pelo navegador', () => {
    expect(preferenciaEfetiva('es')).toBe('es');
    expect(preferenciaEfetiva('sistema')).toBe('pt-BR');
  });
});
