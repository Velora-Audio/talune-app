import { describe, expect, it } from 'vitest';
import { calcularColunasDinamicas, calcularInicioMaximo, fatiarJanela, type ItemTrilho } from './GradePaginada.svelte';

describe('GradePaginada helpers', () => {
  const itensMock: ItemTrilho[] = Array.from({ length: 55 }, (_, i) => ({
    id: `item-${i + 1}`,
    titulo: `Item ${i + 1}`,
    subtitulo: `Sub ${i + 1}`,
    imagemId: null,
    tipo: 'album',
    qualidade: null,
  }));

  it('calcula colunas dinâmicas respeitando o mínimo de 5 e máximo de 10', () => {
    expect(calcularColunasDinamicas(0, 1443)).toBe(5);
    expect(calcularColunasDinamicas(0, 1520)).toBe(5);
    expect(calcularColunasDinamicas(0, 1700)).toBe(8);
    expect(calcularColunasDinamicas(0, 1880)).toBe(10);
    expect(calcularColunasDinamicas(0, 1910)).toBe(10);
    expect(calcularColunasDinamicas(0, 2550)).toBe(10);
    expect(calcularColunasDinamicas(0, 0)).toBe(5);
    expect(calcularColunasDinamicas(900)).toBe(5);
  });

  it('trava o início para a janela ficar sempre cheia', () => {
    expect(calcularInicioMaximo(14, 5)).toBe(9);
    expect(calcularInicioMaximo(5, 5)).toBe(0);
    expect(calcularInicioMaximo(3, 5)).toBe(0);
    expect(calcularInicioMaximo(50, 10)).toBe(40);
    expect(calcularInicioMaximo(0, 5)).toBe(0);
  });

  it('fatia a janela andando de 1 em 1 sem esvaziar o fim', () => {
    expect(fatiarJanela(itensMock, 0, 5).map((item) => item.id)).toEqual([
      'item-1',
      'item-2',
      'item-3',
      'item-4',
      'item-5',
    ]);
    expect(fatiarJanela(itensMock, 1, 5).map((item) => item.id)).toEqual([
      'item-2',
      'item-3',
      'item-4',
      'item-5',
      'item-6',
    ]);
    expect(fatiarJanela(itensMock, 999, 5).map((item) => item.id)).toEqual([
      'item-51',
      'item-52',
      'item-53',
      'item-54',
      'item-55',
    ]);
  });
});
