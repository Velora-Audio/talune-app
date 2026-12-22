import { describe, expect, it } from 'vitest';
import { deveAlternarFila } from './atalhoFila';

describe('deveAlternarFila', () => {
  it('aceita Ctrl+Shift+F e Cmd+Shift+F', () => {
    expect(deveAlternarFila({ key: 'f', ctrlKey: true, shiftKey: true })).toBe(true);
    expect(deveAlternarFila({ key: 'F', metaKey: true, shiftKey: true })).toBe(true);
  });

  it('recusa sem modificador, com Alt, repetição ou evento já tratado', () => {
    expect(deveAlternarFila({ key: 'f' })).toBe(false);
    expect(deveAlternarFila({ key: 'f', ctrlKey: true })).toBe(false);
    expect(deveAlternarFila({ key: 'f', ctrlKey: true, shiftKey: true, altKey: true })).toBe(false);
    expect(deveAlternarFila({ key: 'f', ctrlKey: true, shiftKey: true, repeat: true })).toBe(false);
    expect(
      deveAlternarFila({ key: 'f', ctrlKey: true, shiftKey: true, defaultPrevented: true }),
    ).toBe(false);
  });

  it('ignora tecla diferente de F', () => {
    expect(deveAlternarFila({ key: 'q', ctrlKey: true, shiftKey: true })).toBe(false);
  });
});
