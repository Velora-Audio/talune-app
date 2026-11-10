import { afterEach, describe, expect, it, vi } from 'vitest';
import {
  definirAccentDoSistema,
  definirModoTocador,
  definirSeloDeQualidade,
  definirTransparencia,
} from './aparencia';
import { accentDoSistema, seloDeQualidade } from './preferenciaLocal.svelte';
import { VARIAVEL_ACCENT } from '../ipc/accent';
import { efeitos } from '../janela/efeitos.svelte';
import { plataforma } from '../janela/plataforma.svelte';
import { modoTocador } from '../ipc/modoTocador.svelte';

function documentoFalso(): Record<string, string> {
  const dataset: Record<string, string> = {};
  vi.stubGlobal('document', { documentElement: { dataset } });
  return dataset;
}

afterEach(() => {
  vi.unstubAllGlobals();
  efeitos.definir(true);
  modoTocador.definir('compacta');
  plataforma.material = null;
  accentDoSistema.definir(true);
  seloDeQualidade.definir(true);
});

describe('aparência', () => {
  it('desligar o accent do sistema remove a variável do documento', () => {
    const propriedades = new Map<string, string>([[VARIAVEL_ACCENT, '#30D158']]);
    vi.stubGlobal('document', {
      documentElement: {
        style: {
          setProperty: (nome: string, valor: string) => propriedades.set(nome, valor),
          removeProperty: (nome: string) => propriedades.delete(nome),
        },
      },
    });

    definirAccentDoSistema(false);

    expect(accentDoSistema.ligado).toBe(false);
    expect(propriedades.has(VARIAVEL_ACCENT)).toBe(false);
  });

  it('liga e desliga o accent sem documento', () => {
    definirAccentDoSistema(false);
    expect(accentDoSistema.ligado).toBe(false);

    definirAccentDoSistema(true);
    expect(accentDoSistema.ligado).toBe(true);
  });

  it('mostra e esconde o selo de qualidade', () => {
    definirSeloDeQualidade(false);
    expect(seloDeQualidade.ligado).toBe(false);

    definirSeloDeQualidade(true);
    expect(seloDeQualidade.ligado).toBe(true);
  });
  it('desliga a transparência e remove o material do documento', () => {
    const dataset = documentoFalso();
    plataforma.material = 'mica';

    definirTransparencia(true);
    expect(efeitos.ligado).toBe(true);
    expect(dataset.material).toBe('mica');

    definirTransparencia(false);
    expect(efeitos.ligado).toBe(false);
    expect(dataset.material).toBeUndefined();
  });

  it('sem material confirmado a transparência não pinta o documento', () => {
    const dataset = documentoFalso();

    definirTransparencia(true);

    expect(efeitos.ligado).toBe(true);
    expect(dataset.material).toBeUndefined();
  });

  it('troca a variante do tocador pela escolha do segmentado', () => {
    definirModoTocador('completa');

    expect(modoTocador.variante).toBe('completa');

    definirModoTocador('compacta');

    expect(modoTocador.variante).toBe('compacta');
  });

  it('descarta variante fora da lista', () => {
    modoTocador.definir('completa');

    definirModoTocador('sobreposta');

    expect(modoTocador.variante).toBe('completa');
  });
});
