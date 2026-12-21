import { describe, expect, it } from 'vitest';
import {
  destinoFinalDaSoltura,
  fendaDaSoltura,
  moverNasProximas,
  removerDaFila,
} from './reordenarFila';

const ids = ['a', 'b', 'c', 'd', 'e'];

describe('moverNasProximas', () => {
  it('sobe uma próxima mantendo a faixa atual e o índice atual', () => {
    expect(moverNasProximas(ids, 1, 3, 2)).toEqual({
      ids: ['a', 'b', 'd', 'c', 'e'],
      indice: 1,
    });
  });

  it('desce uma próxima até o fim', () => {
    expect(moverNasProximas(ids, 1, 2, 4)).toEqual({
      ids: ['a', 'b', 'd', 'e', 'c'],
      indice: 1,
    });
  });

  it('não altera a lista de entrada', () => {
    const original = [...ids];
    moverNasProximas(ids, 1, 3, 2);
    expect(ids).toEqual(original);
  });

  it('recusa mover a faixa atual, o histórico ou para cima da atual', () => {
    expect(moverNasProximas(ids, 2, 2, 3)).toBeNull();
    expect(moverNasProximas(ids, 2, 1, 3)).toBeNull();
    expect(moverNasProximas(ids, 2, 3, 2)).toBeNull();
    expect(moverNasProximas(ids, 2, 4, 1)).toBeNull();
  });

  it('recusa índice fora da fila, fracionário e movimento nulo', () => {
    expect(moverNasProximas(ids, 0, 5, 1)).toBeNull();
    expect(moverNasProximas(ids, 0, 1, 5)).toBeNull();
    expect(moverNasProximas(ids, 0, 1.5, 2)).toBeNull();
    expect(moverNasProximas(ids, 0, 2, 2)).toBeNull();
    expect(moverNasProximas([], 0, 1, 2)).toBeNull();
  });

  it('move faixa repetida pela posição, não pelo id', () => {
    expect(moverNasProximas(['x', 'y', 'x', 'z'], 0, 2, 1)).toEqual({
      ids: ['x', 'x', 'y', 'z'],
      indice: 0,
    });
  });
});

describe('removerDaFila', () => {
  it('remove uma próxima sem mexer no índice atual', () => {
    expect(removerDaFila(ids, 1, 3)).toEqual({ ids: ['a', 'b', 'c', 'e'], indice: 1 });
  });

  it('remove do histórico e recua o índice atual', () => {
    expect(removerDaFila(ids, 2, 0)).toEqual({ ids: ['b', 'c', 'd', 'e'], indice: 1 });
  });

  it('recusa remover a faixa atual e índices inválidos', () => {
    expect(removerDaFila(ids, 2, 2)).toBeNull();
    expect(removerDaFila(ids, 2, -1)).toBeNull();
    expect(removerDaFila(ids, 2, 5)).toBeNull();
    expect(removerDaFila(ids, 2, 0.5)).toBeNull();
  });
});

describe('soltura por arrasto', () => {
  it('conta quantas linhas ficam acima do ponteiro', () => {
    const centros = [10, 30, 50];
    expect(fendaDaSoltura(0, centros)).toBe(0);
    expect(fendaDaSoltura(20, centros)).toBe(1);
    expect(fendaDaSoltura(49, centros)).toBe(2);
    expect(fendaDaSoltura(90, centros)).toBe(3);
    expect(fendaDaSoltura(5, [])).toBe(0);
  });

  it('converte "soltar antes da linha N" no índice final', () => {
    expect(destinoFinalDaSoltura(3, 1)).toBe(1);
    expect(destinoFinalDaSoltura(3, 3)).toBe(3);
    expect(destinoFinalDaSoltura(3, 4)).toBe(3);
    expect(destinoFinalDaSoltura(3, 5)).toBe(4);
    expect(destinoFinalDaSoltura(1, 5)).toBe(4);
  });
});
