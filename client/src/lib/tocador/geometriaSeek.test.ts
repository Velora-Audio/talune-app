import { describe, expect, it } from 'vitest';
import { esquerdaPolegarPx, formatarTempoMs, fracaoDeX } from './geometriaSeek';

describe('geometriaSeek', () => {
  it('fracaoDeX: centro da trilha vira metade', () => {
    expect(fracaoDeX(50, 100)).toBeCloseTo(0.5, 6);
    expect(fracaoDeX(0, 100)).toBe(0);
    expect(fracaoDeX(100, 100)).toBe(1);
  });

  it('fracaoDeX: largura mínima não divide por zero', () => {
    expect(fracaoDeX(5, 10, 0.0005, 16)).toBe(0);
    expect(fracaoDeX(5, 0)).toBe(0);
  });

  it('esquerdaPolegarPx: polegar fica dentro da trilha', () => {
    expect(esquerdaPolegarPx(0, 100)).toBe(0);
    expect(esquerdaPolegarPx(1, 100)).toBe(100);
    expect(esquerdaPolegarPx(0.5, 100)).toBe(50);
  });

  it('formatarTempoMs: minutos e horas vindos de geometriaSeek', () => {
    expect(formatarTempoMs(0)).toBe('0:00');
    expect(formatarTempoMs(65_000)).toBe('1:05');
  });
});
