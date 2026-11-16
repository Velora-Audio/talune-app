import { afterEach, describe, expect, it, vi } from 'vitest';
import { TocandoAgora } from './tocandoAgora.svelte';

afterEach(() => {
  vi.unstubAllGlobals();
});

interface ElementoFalso {
  isConnected: boolean;
  focos: number;
  focus: () => void;
}

function elemento(isConnected = true): ElementoFalso {
  const falso: ElementoFalso = {
    isConnected,
    focos: 0,
    focus: () => {
      falso.focos += 1;
    },
  };
  return falso;
}

describe('TocandoAgora', () => {
  it('nasce fechada e alterna pelo estado', () => {
    const estado = new TocandoAgora();

    expect(estado.aberta).toBe(false);
    estado.abrir();
    expect(estado.aberta).toBe(true);
    estado.alternar();
    expect(estado.aberta).toBe(false);
    estado.alternar();
    expect(estado.aberta).toBe(true);
  });

  it('devolve o foco ao elemento que abriu', () => {
    const botao = elemento();
    vi.stubGlobal('document', { activeElement: botao });
    const estado = new TocandoAgora();

    estado.abrir();
    estado.fechar();

    expect(estado.aberta).toBe(false);
    expect(botao.focos).toBe(1);
  });

  it('não devolve o foco quando o elemento saiu da árvore', () => {
    const botao = elemento(false);
    vi.stubGlobal('document', { activeElement: botao });
    const estado = new TocandoAgora();

    estado.abrir();
    estado.fechar();

    expect(botao.focos).toBe(0);
  });

  it('fechar sem abrir não mexe em foco nenhum', () => {
    const botao = elemento();
    vi.stubGlobal('document', { activeElement: botao });
    const estado = new TocandoAgora();

    estado.fechar();

    expect(estado.aberta).toBe(false);
    expect(botao.focos).toBe(0);
  });

  it('abrir duas vezes não troca o alvo guardado', () => {
    const primeiro = elemento();
    const segundo = elemento();
    vi.stubGlobal('document', { activeElement: primeiro });
    const estado = new TocandoAgora();

    estado.abrir();
    vi.stubGlobal('document', { activeElement: segundo });
    estado.abrir();
    estado.fechar();

    expect(primeiro.focos).toBe(1);
    expect(segundo.focos).toBe(0);
  });

  it('sem documento no ambiente não quebra', () => {
    const estado = new TocandoAgora();

    estado.abrir();
    estado.fechar();

    expect(estado.aberta).toBe(false);
  });
});
