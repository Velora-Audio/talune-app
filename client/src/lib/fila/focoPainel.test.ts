import { describe, expect, it } from 'vitest';
import { focoDentroDoPainel } from './focoPainel';

function elemento(): Element {
  return {} as Element;
}

describe('focoDentroDoPainel', () => {
  it('aceita o foco dentro do painel', () => {
    const ativo = elemento();
    const raiz = { contains: (alvo: Node | null) => alvo === ativo } as unknown as Element;

    expect(focoDentroDoPainel(raiz, ativo)).toBe(true);
  });

  it('recusa o foco fora do painel', () => {
    const raiz = { contains: () => false } as unknown as Element;

    expect(focoDentroDoPainel(raiz, elemento())).toBe(false);
  });

  it('sem painel ou sem foco não fecha por Esc', () => {
    expect(focoDentroDoPainel(null, elemento())).toBe(false);
    expect(focoDentroDoPainel(elemento(), null)).toBe(false);
  });
});
