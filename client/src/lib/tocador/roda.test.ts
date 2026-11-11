import { describe, expect, it } from 'vitest';
import { deltaRodaPx, ehGestoVertical, PIXELS_POR_PASSO_RODA } from './roda';

describe('roda', () => {
  it('mantém pixels e converte linhas e páginas', () => {
    expect(deltaRodaPx(3, 0)).toBe(3);
    expect(deltaRodaPx(1, 1)).toBe(PIXELS_POR_PASSO_RODA * 0.4);
    expect(deltaRodaPx(1, 2)).toBe(PIXELS_POR_PASSO_RODA * 8);
    expect(deltaRodaPx(Number.NaN, 0)).toBe(0);
  });

  it('só trata como vertical quando o eixo Y domina', () => {
    expect(ehGestoVertical(0, 4)).toBe(true);
    expect(ehGestoVertical(6, 4)).toBe(false);
    expect(ehGestoVertical(0, 0)).toBe(false);
  });
});
