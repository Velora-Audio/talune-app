export interface PlanoDeFila {
  ids: string[];
  indice: number;
}

function dentroDaFila(indice: number, total: number): boolean {
  return Number.isInteger(indice) && indice >= 0 && indice < total;
}

export function moverNasProximas(
  ids: readonly string[],
  indiceAtual: number,
  de: number,
  para: number,
): PlanoDeFila | null {
  if (!dentroDaFila(de, ids.length) || !dentroDaFila(para, ids.length)) return null;
  if (de <= indiceAtual || para <= indiceAtual || de === para) return null;
  const proxima = [...ids];
  const [movida] = proxima.splice(de, 1);
  if (movida === undefined) return null;
  proxima.splice(para, 0, movida);
  return { ids: proxima, indice: indiceAtual };
}

export function removerDaFila(
  ids: readonly string[],
  indiceAtual: number,
  indice: number,
): PlanoDeFila | null {
  if (!dentroDaFila(indice, ids.length) || indice === indiceAtual) return null;
  return {
    ids: ids.filter((_, posicao) => posicao !== indice),
    indice: indice < indiceAtual ? indiceAtual - 1 : indiceAtual,
  };
}

export function fendaDaSoltura(y: number, centros: readonly number[]): number {
  return centros.filter((centro) => centro < y).length;
}

export function destinoFinalDaSoltura(de: number, antesDe: number): number {
  return antesDe > de ? antesDe - 1 : antesDe;
}
