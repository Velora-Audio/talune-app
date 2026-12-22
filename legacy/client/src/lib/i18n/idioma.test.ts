import { afterEach, describe, expect, it, vi } from 'vitest';
import { formatarData, formatarNumero, plural, t } from './dicionario';
import { definirIdioma, idiomaAtual, resolverIdiomaInicial, resolverIdiomaSistema } from './idioma.svelte';
import { DICIONARIOS, dicionarioAtivo } from './mapa';
import { en } from './en';
import { es } from './es';
import { ptBR } from './pt-BR';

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
  idiomaAtual.definir('pt-BR');
  try {
    globalThis.localStorage?.removeItem('talune.idioma');
  } catch {
    return;
  }
});

describe('resolverIdiomaInicial', () => {
  it('usa o idioma gravado quando é válido', () => {
    vi.stubGlobal('localStorage', armazemFalso({ 'talune.idioma': 'es' }));
    vi.stubGlobal('navigator', { language: 'en-US' });

    expect(resolverIdiomaInicial()).toBe('es');
  });

  it('resolve pt do navegador para pt-BR', () => {
    vi.stubGlobal('localStorage', armazemFalso());
    vi.stubGlobal('navigator', { language: 'pt-PT' });

    expect(resolverIdiomaInicial()).toBe('pt-BR');
  });

  it('resolve es do navegador para es', () => {
    vi.stubGlobal('localStorage', armazemFalso());
    vi.stubGlobal('navigator', { language: 'es-MX' });

    expect(resolverIdiomaInicial()).toBe('es');
  });

  it('resolve en do navegador para en', () => {
    vi.stubGlobal('localStorage', armazemFalso());
    vi.stubGlobal('navigator', { language: 'en-US' });

    expect(resolverIdiomaInicial()).toBe('en');
  });

  it('resolve o resto dos idiomas para en', () => {
    vi.stubGlobal('localStorage', armazemFalso());
    vi.stubGlobal('navigator', { language: 'fr-FR' });

    expect(resolverIdiomaInicial()).toBe('en');
  });

  it('descarta valor gravado inválido e resolve pelo navegador', () => {
    vi.stubGlobal('localStorage', armazemFalso({ 'talune.idioma': 'fr' }));
    vi.stubGlobal('navigator', { language: 'es-ES' });

    expect(resolverIdiomaInicial()).toBe('es');
  });

  it('sem navegador cai no fallback pt-BR', () => {
    vi.stubGlobal('localStorage', armazemFalso());
    vi.stubGlobal('navigator', undefined);

    expect(resolverIdiomaInicial()).toBe('pt-BR');
  });
});

describe('definirIdioma', () => {
  it('troca o store e grava a escolha', () => {
    const armazem = armazemFalso();
    vi.stubGlobal('localStorage', armazem);
    vi.stubGlobal('navigator', { language: 'pt-BR' });

    definirIdioma('en');

    expect(idiomaAtual.atual).toBe('en');
    expect(armazem.dados.get('talune.idioma')).toBe('en');
  });

  it('espelha o idioma no lang do documento', () => {
    vi.stubGlobal('localStorage', armazemFalso());
    vi.stubGlobal('document', { documentElement: { lang: '' } });

    definirIdioma('es');

    expect(document.documentElement.lang).toBe('es');
  });
});

describe('resolverIdiomaSistema', () => {
  it('resolve pelo navegador ignorando o gravado', () => {
    vi.stubGlobal('localStorage', armazemFalso({ 'talune.idioma': 'es' }));
    vi.stubGlobal('navigator', { language: 'en-US' });

    expect(resolverIdiomaSistema()).toBe('en');
  });

  it('sem navegador cai no fallback pt-BR', () => {
    vi.stubGlobal('localStorage', armazemFalso());
    vi.stubGlobal('navigator', undefined);

    expect(resolverIdiomaSistema()).toBe('pt-BR');
  });
});

describe('dicionarioAtivo', () => {
  it('acompanha o idioma atual', () => {
    vi.stubGlobal('localStorage', armazemFalso());

    definirIdioma('en');

    expect(dicionarioAtivo()).toBe(DICIONARIOS.en);
    expect(dicionarioAtivo()['tentar-de-novo']).toBe('Try again');
  });

  it('mantém as três línguas com as mesmas chaves', () => {
    const chaves = Object.keys(ptBR).sort();

    expect(chaves.length).toBeGreaterThan(30);
    expect(Object.keys(en).sort()).toEqual(chaves);
    expect(Object.keys(es).sort()).toEqual(chaves);
  });
});

describe('t', () => {
  it('interpola parâmetros com {nome}', () => {
    expect(t({ saudacao: 'Olá, {nome}!' }, 'saudacao', { nome: 'Ana' })).toBe('Olá, Ana!');
  });

  it('mantém o placeholder sem parâmetro', () => {
    expect(t({ saudacao: 'Olá, {nome}!' }, 'saudacao')).toBe('Olá, {nome}!');
  });

  it('devolve a chave quando falta tradução', () => {
    expect(t({}, 'ausente')).toBe('ausente');
  });
});

describe('plural', () => {
  it('usa one no zero e no singular em pt-BR', () => {
    expect(plural(0, 'faixa', 'faixas')).toBe('faixa');
    expect(plural(1, 'faixa', 'faixas')).toBe('faixa');
    expect(plural(2, 'faixa', 'faixas')).toBe('faixas');
  });

  it('usa as regras do locale informado', () => {
    expect(plural(1, 'track', 'tracks', 'en')).toBe('track');
    expect(plural(2, 'track', 'tracks', 'en')).toBe('tracks');
  });
});

describe('formatar', () => {
  it('formata número pelo locale', () => {
    expect(formatarNumero(1234.5, 'pt-BR')).toBe('1.234,5');
  });

  it('formata data pelo locale', () => {
    expect(formatarData(new Date(2026, 0, 2, 12), 'pt-BR')).toContain('2026');
  });
});
