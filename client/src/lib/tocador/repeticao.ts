export function proximoModoRepeticao(atual: string | null, modos?: readonly string[]): string {
  const lista = modos && modos.length > 0 ? modos : ['Off', 'All', 'One'];
  const indice = atual ? lista.indexOf(atual) : -1;
  if (indice === -1) return lista[1] ?? lista[0] ?? 'Off';
  return lista[(indice + 1) % lista.length] ?? 'Off';
}

export function rotuloRepeticao(atual: string | null): string {
  if (atual === 'All') return 'Repetir: tudo';
  if (atual === 'One') return 'Repetir: esta faixa';
  return 'Repetir: desligado';
}
