import type { Dicionario } from './i18n/dicionario';
import { formatarNumero, t } from './i18n/index';
import { mensagemDoErro } from './ipc/falha';

export function descreverErroBiblioteca(erro: unknown, reserva?: string): string {
  return mensagemDoErro(erro, reserva ?? 'A biblioteca não respondeu à consulta.');
}

export function rotuloTotal(total: number, dicio?: Dicionario, locale = 'pt-BR'): string {
  if (!dicio) return total === 1 ? '1 item' : `${total} itens`;
  if (total === 1) return t(dicio, 'biblioteca.total.um');
  return t(dicio, 'biblioteca.total.outros', { total: formatarNumero(total, locale) });
}
