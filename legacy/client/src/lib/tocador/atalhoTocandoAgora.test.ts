import { describe, expect, it } from 'vitest';
import { deveAlternarTocandoAgora } from './atalhoTocandoAgora';

function alvo(campo: boolean): EventTarget {
  return { closest: () => (campo ? {} : null) } as unknown as EventTarget;
}

const corpo = alvo(false);

describe('deveAlternarTocandoAgora', () => {
  it('responde à tecla L nas duas caixas', () => {
    expect(deveAlternarTocandoAgora({ key: 'l', target: corpo })).toBe(true);
    expect(deveAlternarTocandoAgora({ key: 'L', target: corpo })).toBe(true);
  });

  it('ignora as outras teclas', () => {
    for (const key of ['k', 'Escape', ' ', 'Enter', 'ArrowLeft']) {
      expect(deveAlternarTocandoAgora({ key, target: corpo })).toBe(false);
    }
  });

  it('ignora quando há modificador', () => {
    for (const modificador of ['ctrlKey', 'metaKey', 'altKey', 'shiftKey'] as const) {
      expect(deveAlternarTocandoAgora({ key: 'l', [modificador]: true, target: corpo })).toBe(false);
    }
  });

  it('ignora repetição e evento já tratado', () => {
    expect(deveAlternarTocandoAgora({ key: 'l', repeat: true, target: corpo })).toBe(false);
    expect(deveAlternarTocandoAgora({ key: 'l', defaultPrevented: true, target: corpo })).toBe(false);
  });

  it('não rouba a tecla de campo de texto', () => {
    expect(deveAlternarTocandoAgora({ key: 'l', target: alvo(true) })).toBe(false);
    expect(
      deveAlternarTocandoAgora({
        key: 'l',
        target: { isContentEditable: true, closest: () => null } as unknown as EventTarget,
      }),
    ).toBe(false);
  });

  it('funciona com alvo que não é elemento', () => {
    expect(deveAlternarTocandoAgora({ key: 'l', target: null })).toBe(true);
  });
});
