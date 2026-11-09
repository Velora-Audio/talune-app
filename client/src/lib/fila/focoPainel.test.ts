import { describe, expect, it } from 'vitest';
import { proximoIndiceFoco, SELETOR_FOCAVEL } from './focoPainel';

describe('proximoIndiceFoco', () => {
  it('avança e volta dentro do painel', () => {
    expect(proximoIndiceFoco(3, 0, false)).toBe(1);
    expect(proximoIndiceFoco(3, 2, false)).toBe(0);
    expect(proximoIndiceFoco(3, 0, true)).toBe(2);
    expect(proximoIndiceFoco(3, 1, true)).toBe(0);
  });

  it('sem foco dentro do painel começa no primeiro', () => {
    expect(proximoIndiceFoco(3, -1, false)).toBe(0);
  });

  it('painel sem focáveis devolve null', () => {
    expect(proximoIndiceFoco(0, -1, false)).toBeNull();
  });

  it('não inclui tabindex -1 no ciclo', () => {
    expect(SELETOR_FOCAVEL).toContain('[tabindex]:not([tabindex="-1"])');
    expect(SELETOR_FOCAVEL).toContain('button:not([disabled])');
  });
});
