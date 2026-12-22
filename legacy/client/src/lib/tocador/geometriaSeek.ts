import { PASSO_SEEK } from './maquinaSeek';

export { formatarTempoMs } from './tempo';

export function fracaoDeX(
  x: number,
  largura: number,
  passo: number = PASSO_SEEK,
  polegarPx = 0,
): number {
  const util = largura - polegarPx;
  if (!(util > 0)) return 0;
  const bruta = (x - polegarPx / 2) / util;
  const limitada = bruta <= 0 ? 0 : bruta >= 1 ? 1 : bruta;
  if (!(passo > 0) || !Number.isFinite(passo)) return limitada;
  const quantizada = Math.round(limitada / passo) * passo;
  return quantizada <= 0 ? 0 : quantizada >= 1 ? 1 : quantizada;
}

export function esquerdaPolegarPx(fracao: number, largura: number): number {
  if (!Number.isFinite(fracao) || !Number.isFinite(largura)) return 0;
  if (fracao <= 0) return 0;
  if (fracao >= 1) return largura;
  return fracao * largura;
}
