import { describe, expect, it } from 'vitest';
import { duracaoISO, formatarTempoMs } from './tempo';

describe('tempo', () => {
  it('formatarTempoMs: formata minutos e horas', () => {
    expect(formatarTempoMs(0)).toBe('0:00');
    expect(formatarTempoMs(65_000)).toBe('1:05');
    expect(formatarTempoMs(3_661_000)).toBe('1:01:01');
  });

  it('formatarTempoMs: valor inválido vira travessão', () => {
    expect(formatarTempoMs(-1)).toBe('–');
    expect(formatarTempoMs(Number.NaN)).toBe('–');
    expect(formatarTempoMs(Number.POSITIVE_INFINITY)).toBe('–');
  });

  it('duracaoISO: gera duração legível por máquina', () => {
    expect(duracaoISO(0)).toBe('PT0S');
    expect(duracaoISO(96_000)).toBe('PT1M36S');
    expect(duracaoISO(3_661_000)).toBe('PT1H1M1S');
  });

  it('duracaoISO: inválido vira nulo', () => {
    expect(duracaoISO(-1)).toBeNull();
    expect(duracaoISO(Number.NaN)).toBeNull();
  });
});
