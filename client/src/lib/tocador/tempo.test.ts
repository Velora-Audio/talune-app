import { describe, expect, it } from 'vitest';
import { formatarTempoMs } from './tempo';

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
});
