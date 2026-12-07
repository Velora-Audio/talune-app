import { describe, expect, it } from 'vitest';
import { formatarBytes } from './formatarBytes';

describe('formatarBytes', () => {
  it('zera valores ausentes ou negativos', () => {
    expect(formatarBytes(0)).toBe('0 B');
    expect(formatarBytes(-10)).toBe('0 B');
    expect(formatarBytes(Number.NaN)).toBe('0 B');
  });

  it('mostra bytes sem decimal', () => {
    expect(formatarBytes(512)).toBe('512 B');
  });

  it('sobe para KB a partir de 1024', () => {
    expect(formatarBytes(1024, 'pt-BR')).toBe('1 KB');
    expect(formatarBytes(1536, 'pt-BR')).toBe('1,5 KB');
    expect(formatarBytes(1536, 'en')).toBe('1.5 KB');
  });

  it('formata MB e GB com uma casa', () => {
    expect(formatarBytes(5 * 1024 * 1024, 'pt-BR')).toBe('5 MB');
    expect(formatarBytes(2.5 * 1024 ** 3, 'en')).toBe('2.5 GB');
  });
});
