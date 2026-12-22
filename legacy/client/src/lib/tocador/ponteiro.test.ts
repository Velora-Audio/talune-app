import { describe, expect, it } from 'vitest';
import { deveCongelarPonteiro, interpolarPonteiro } from './ponteiro';

describe('ponteiro', () => {
  it('interpolarPonteiro: avança com relógio e trava na duração', () => {
    expect(
      interpolarPonteiro({ posicaoMs: 10_000, duracaoMs: 60_000, emMs: 1_000, tocando: true }, 3_000),
    ).toBe(12_000);
    expect(
      interpolarPonteiro({ posicaoMs: 59_000, duracaoMs: 60_000, emMs: 1_000, tocando: true }, 6_000),
    ).toBe(60_000);
  });

  it('deveCongelarPonteiro: pausa, guia oculta ou duração zero congelam', () => {
    expect(deveCongelarPonteiro(false, true, 60_000)).toBe(true);
    expect(deveCongelarPonteiro(true, false, 60_000)).toBe(true);
    expect(deveCongelarPonteiro(true, true, 0)).toBe(true);
    expect(deveCongelarPonteiro(true, true, 60_000)).toBe(false);
  });

  it('interpolarPonteiro: fim de faixa mantém posição final', () => {
    expect(
      interpolarPonteiro({ posicaoMs: 60_000, duracaoMs: 60_000, emMs: 1_000, tocando: true }, 9_000),
    ).toBe(60_000);
    expect(
      interpolarPonteiro(
        { posicaoMs: 60_000, duracaoMs: 60_000, emMs: 1_000, tocando: false },
        9_000,
      ),
    ).toBe(60_000);
  });
});
