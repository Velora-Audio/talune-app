const MODOS = ['Off', 'All', 'One'] as const;

export type ModoRepeticao = (typeof MODOS)[number];

export const REPETIR_DESLIGADO: ModoRepeticao = 'Off';

export function proximoModoRepeticao(atual: string | null): ModoRepeticao {
  const indice = MODOS.indexOf(atual as ModoRepeticao);
  if (indice === -1) return MODOS[1] ?? REPETIR_DESLIGADO;
  return MODOS[(indice + 1) % MODOS.length] ?? REPETIR_DESLIGADO;
}

export function rotuloRepeticao(atual: string | null): string {
  if (atual === 'All') return 'Repetir: todas';
  if (atual === 'One') return 'Repetir: uma';
  return 'Repetir: desligado';
}
