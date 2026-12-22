export const PIXELS_POR_PASSO_RODA = 100;

export function deltaRodaPx(delta: number, modo: number): number {
  if (!Number.isFinite(delta)) return 0;
  if (modo === 1) return delta * PIXELS_POR_PASSO_RODA * 0.4;
  if (modo === 2) return delta * PIXELS_POR_PASSO_RODA * 8;
  return delta;
}

export function ehGestoVertical(deltaX: number, deltaY: number): boolean {
  return deltaY !== 0 && Math.abs(deltaY) > Math.abs(deltaX);
}
