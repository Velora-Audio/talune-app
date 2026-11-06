export type EstadoCaixa = 'idle' | 'playing';

export function estadoCaixa(tocando: boolean, faixaId: string): EstadoCaixa {
  if (tocando && faixaId !== '') return 'playing';
  return 'idle';
}
