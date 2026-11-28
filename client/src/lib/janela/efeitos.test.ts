import { describe, expect, it } from 'vitest';
import { efeitos, EfeitosTransparencia } from './efeitos.svelte';

describe('efeitos de transparência', () => {
  it('começa ligado, padrão nos alvos Apple e Windows', () => {
    const alvo = new EfeitosTransparencia();

    expect(alvo.ligado).toBe(true);
  });

  it('liga e desliga por comando', () => {
    const alvo = new EfeitosTransparencia();

    alvo.definir(false);
    expect(alvo.ligado).toBe(false);

    alvo.definir(true);
    expect(alvo.ligado).toBe(true);
  });

  it('expõe uma store única para as telas', () => {
    expect(efeitos).toBeInstanceOf(EfeitosTransparencia);
  });
});
