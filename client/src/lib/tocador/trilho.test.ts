import { describe, expect, it } from 'vitest';
import {
  ehTeclaTrilho,
  fracaoDeClienteX,
  fracaoDeClienteY,
  fracaoPorPasso,
  fracaoPorRoda,
  fracaoPorTecla,
  limitarFracao,
  PASSO_TRILHO_PAGINA,
  PASSO_TRILHO_RODA,
  PASSO_TRILHO_TECLA,
} from './trilho';

describe('trilho', () => {
  it('limitarFracao prende em 0..1 e neutraliza valor inválido', () => {
    expect(limitarFracao(-2)).toBe(0);
    expect(limitarFracao(0.42)).toBe(0.42);
    expect(limitarFracao(3)).toBe(1);
    expect(limitarFracao(Number.NaN)).toBe(0);
    expect(limitarFracao(Number.POSITIVE_INFINITY)).toBe(0);
  });

  it('fracaoDeClienteX converte o clique em fração do trilho', () => {
    expect(fracaoDeClienteX(200, 100)).toBe(0.5);
    expect(fracaoDeClienteX(200, 0)).toBe(0);
    expect(fracaoDeClienteX(200, 200)).toBe(1);
    expect(fracaoDeClienteX(200, 260)).toBe(1);
    expect(fracaoDeClienteX(200, -30)).toBe(0);
  });

  it('fracaoDeClienteX devolve 0 sem largura útil ou com X inválido', () => {
    expect(fracaoDeClienteX(0, 40)).toBe(0);
    expect(fracaoDeClienteX(-10, 40)).toBe(0);
    expect(fracaoDeClienteX(200, Number.NaN)).toBe(0);
  });

  it('fracaoDeClienteY converte o clique de baixo para cima', () => {
    expect(fracaoDeClienteY(200, 0)).toBe(1);
    expect(fracaoDeClienteY(200, 200)).toBe(0);
    expect(fracaoDeClienteY(200, 100)).toBe(0.5);
    expect(fracaoDeClienteY(200, -30)).toBe(1);
    expect(fracaoDeClienteY(200, 260)).toBe(0);
  });

  it('fracaoDeClienteY devolve 0 sem altura útil ou com Y inválido', () => {
    expect(fracaoDeClienteY(0, 40)).toBe(0);
    expect(fracaoDeClienteY(-10, 40)).toBe(0);
    expect(fracaoDeClienteY(200, Number.NaN)).toBe(0);
    expect(fracaoDeClienteY(Number.NaN, 40)).toBe(0);
  });

  it('fracaoPorPasso soma e limita na faixa', () => {
    expect(fracaoPorPasso(0.5, 0.1)).toBeCloseTo(0.6, 6);
    expect(fracaoPorPasso(0.95, 0.1)).toBe(1);
    expect(fracaoPorPasso(0.05, -0.1)).toBe(0);
    expect(fracaoPorPasso(0.5, 0)).toBe(0.5);
    expect(fracaoPorPasso(0.5, Number.NaN)).toBe(0.5);
  });

  it('fracaoPorRoda sobe ao rolar para cima e desce ao rolar para baixo', () => {
    expect(fracaoPorRoda(0.5, -100)).toBeCloseTo(0.5 + PASSO_TRILHO_RODA, 6);
    expect(fracaoPorRoda(0.5, 100)).toBeCloseTo(0.5 - PASSO_TRILHO_RODA, 6);
    expect(fracaoPorRoda(0.5, 0)).toBe(0.5);
    expect(fracaoPorRoda(1, -100)).toBe(1);
    expect(fracaoPorRoda(0, 100)).toBe(0);
    expect(fracaoPorRoda(0.5, -100, 0.2)).toBeCloseTo(0.7, 6);
    expect(fracaoPorRoda(0.5, -4)).toBeCloseTo(0.5 + PASSO_TRILHO_RODA * 0.04, 6);
  });

  it('fracaoPorTecla cobre setas, página e bordas', () => {
    expect(fracaoPorTecla(0.5, 'ArrowUp')).toBeCloseTo(0.5 + PASSO_TRILHO_TECLA, 6);
    expect(fracaoPorTecla(0.5, 'ArrowDown')).toBeCloseTo(0.5 - PASSO_TRILHO_TECLA, 6);
    expect(fracaoPorTecla(0.5, 'PageUp')).toBeCloseTo(0.5 + PASSO_TRILHO_PAGINA, 6);
    expect(fracaoPorTecla(0.5, 'PageDown')).toBeCloseTo(0.5 - PASSO_TRILHO_PAGINA, 6);
    expect(fracaoPorTecla(0.4, 'Home')).toBe(0);
    expect(fracaoPorTecla(0.4, 'End')).toBe(1);
  });

  it('fracaoPorTecla respeita passos próprios do controle', () => {
    expect(fracaoPorTecla(0.5, 'ArrowUp', 0.01, 0.25)).toBeCloseTo(0.51, 6);
    expect(fracaoPorTecla(0.5, 'PageUp', 0.01, 0.25)).toBeCloseTo(0.75, 6);
  });

  it('ehTeclaTrilho aceita só as seis teclas do controle', () => {
    expect(ehTeclaTrilho('ArrowUp')).toBe(true);
    expect(ehTeclaTrilho('PageDown')).toBe(true);
    expect(ehTeclaTrilho('Home')).toBe(true);
    expect(ehTeclaTrilho('End')).toBe(true);
    expect(ehTeclaTrilho('Escape')).toBe(false);
    expect(ehTeclaTrilho('a')).toBe(false);
  });
});
