import { describe, expect, it, vi } from 'vitest';
import { observarAlturaReprodutor } from './reprodutorAltura';

function elementoFake(altura: number): { elemento: HTMLElement; definir: ReturnType<typeof vi.fn> } {
  const definir = vi.fn();
  const casca = { style: { setProperty: definir } };
  const elemento = {
    offsetHeight: altura,
    closest: vi.fn(() => casca),
  } as unknown as HTMLElement;

  return { elemento, definir };
}

function instalarObservadorFake(): { gatilho: () => void; desligar: ReturnType<typeof vi.fn> } {
  let gatilho = (): void => undefined;
  const desligar = vi.fn();
  vi.stubGlobal(
    'ResizeObserver',
    class {
      observe = vi.fn();
      disconnect = desligar;
      constructor(acao: () => void) {
        gatilho = acao;
      }
    },
  );

  return {
    gatilho: () => gatilho(),
    desligar,
  };
}

describe('reprodutorAltura', () => {
  it('mede na hora e escreve a altura na casca', () => {
    instalarObservadorFake();

    const { elemento, definir } = elementoFake(88);
    observarAlturaReprodutor(elemento);

    expect(definir).toHaveBeenCalledWith('--reprodutor-altura', '88px');
    vi.unstubAllGlobals();
  });

  it('reage a mudanças e para ao desconectar', () => {
    const { gatilho, desligar } = instalarObservadorFake();

    const { elemento, definir } = elementoFake(88);
    const parar = observarAlturaReprodutor(elemento);

    (elemento as unknown as { offsetHeight: number }).offsetHeight = 120;
    gatilho();
    expect(definir).toHaveBeenLastCalledWith('--reprodutor-altura', '120px');

    parar();
    expect(desligar).toHaveBeenCalledOnce();
    vi.unstubAllGlobals();
  });

  it('sem casca por perto não quebra', () => {
    instalarObservadorFake();
    const elemento = {
      offsetHeight: 88,
      closest: vi.fn(() => null),
    } as unknown as HTMLElement;

    expect(() => observarAlturaReprodutor(elemento)()).not.toThrow();
    vi.unstubAllGlobals();
  });
});
