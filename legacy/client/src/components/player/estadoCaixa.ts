export type EstadoCaixa = 'idle' | 'playing';

export function estadoCaixa(faixaId: string): EstadoCaixa {
  return faixaId === '' ? 'idle' : 'playing';
}
