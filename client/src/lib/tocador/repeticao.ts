import type { Dicionario } from '../i18n/dicionario';
import { t } from '../i18n/dicionario';
import { ptBR } from '../i18n/pt-BR';

export function proximoModoRepeticao(atual: string | null, modos?: readonly string[]): string {
  const lista = modos && modos.length > 0 ? modos : ['Off', 'All', 'One'];
  const indice = atual ? lista.indexOf(atual) : -1;
  if (indice === -1) return lista[1] ?? lista[0] ?? 'Off';
  return lista[(indice + 1) % lista.length] ?? 'Off';
}

export function rotuloRepeticao(atual: string | null, dicio?: Dicionario | null): string {
  const base = dicio ?? ptBR;
  if (atual === 'All') return t(base, 'player.repetir.tudo');
  if (atual === 'One') return t(base, 'player.repetir.uma');
  return t(base, 'player.repetir.desligado');
}
