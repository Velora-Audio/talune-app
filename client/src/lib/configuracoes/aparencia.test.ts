import { afterEach, describe, expect, it, vi } from 'vitest';
import { definirModoTocador, definirTransparencia } from './aparencia';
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
});

describe('aparência', () => {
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
