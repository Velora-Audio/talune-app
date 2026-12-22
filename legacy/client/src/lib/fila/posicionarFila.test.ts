import { describe, expect, it } from 'vitest';
import { rolarAreaParaOTopo } from './posicionarFila';

function caixa(topo: number, rolagem = 0) {
  return {
    scrollTop: rolagem,
    getBoundingClientRect: () => ({ top: topo }),
  } as unknown as HTMLElement;
}

describe('rolarAreaParaOTopo', () => {
  it('soma à rolagem da área a distância do alvo até o topo dela', () => {
    const area = caixa(100, 40);
    const alvo = caixa(260);

    rolarAreaParaOTopo(area, alvo);

    expect(area.scrollTop).toBe(200);
  });

  it('não mexe quando o alvo já está no topo', () => {
    const area = caixa(100, 40);

    rolarAreaParaOTopo(area, caixa(100));

    expect(area.scrollTop).toBe(40);
  });

  it('volta a rolagem quando o alvo está acima do topo visível', () => {
    const area = caixa(100, 300);

    rolarAreaParaOTopo(area, caixa(20));

    expect(area.scrollTop).toBe(220);
  });

  it('só escreve na própria área, nunca em ancestral', () => {
    const ancestral = caixa(0, 7);
    const area = Object.assign(caixa(100, 0), { parentElement: ancestral });

    rolarAreaParaOTopo(area, caixa(180));

    expect(ancestral.scrollTop).toBe(7);
  });
});
