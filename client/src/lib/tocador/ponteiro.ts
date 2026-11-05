export interface PonteiroRelatado {
  posicaoMs: number;
  duracaoMs: number;
  emMs: number;
  tocando: boolean;
}

export function interpolarPonteiro(relatado: PonteiroRelatado, agoraMs: number): number {
  const base = Number.isFinite(relatado.posicaoMs) ? Math.max(0, relatado.posicaoMs) : 0;
  const duracao = relatado.duracaoMs;
  if (!relatado.tocando || !(duracao > 0)) {
    if (duracao > 0) return Math.min(base, duracao);
    return base;
  }
  const decorrido = agoraMs - relatado.emMs;
  const estimado = base + (decorrido > 0 ? decorrido : 0);
  return Math.min(estimado, duracao);
}

export function deveCongelarPonteiro(
  tocando: boolean,
  visivel: boolean,
  duracaoMs: number,
): boolean {
  return !tocando || !visivel || !(duracaoMs > 0);
}
