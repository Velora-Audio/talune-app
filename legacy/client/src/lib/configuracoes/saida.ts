import type { OutputFallback } from '../ipc/types';
import type { Dicionario } from '../i18n/dicionario';
import { t } from '../i18n/dicionario';

function texto(dicio: Dicionario | undefined, chave: string, padrao: string): string {
  return dicio ? t(dicio, chave) : padrao;
}

const CAUSAS: Record<string, string> = {
  device_busy: 'A saída exclusiva está em uso por outro processo.',
  format_unsupported: 'A saída não aceitou o formato pedido.',
  device_not_found: 'O dispositivo escolhido não foi encontrado.',
};

function causaLocalizada(codigo: string, dicio?: Dicionario): string {
  if (!dicio) return CAUSAS[codigo] ?? 'A saída não aceitou o modo pedido.';
  if (codigo === 'device_busy') return t(dicio, 'ajustes.saida.causa-ocupada');
  if (codigo === 'format_unsupported') return t(dicio, 'ajustes.saida.causa-formato');
  if (codigo === 'device_not_found') return t(dicio, 'ajustes.saida.causa-ausente');
  return t(dicio, 'ajustes.saida.causa-padrao');
}

export function rotuloModoSaida(modo: string | null | undefined, dicio?: Dicionario): string {
  if (modo === 'exclusive') return texto(dicio, 'ajustes.saida.modo-exclusivo', 'exclusivo');
  if (modo === 'shared') return texto(dicio, 'ajustes.saida.modo-compartilhado', 'compartilhado');
  return texto(dicio, 'ajustes.saida.modo-desconhecido', 'desconhecido');
}

export function textoFallbackSaida(
  fallback: OutputFallback | null | undefined,
  dicio?: Dicionario,
): string | null {
  if (!fallback) return null;
  const causa = causaLocalizada(fallback.code, dicio);
  const modo = rotuloModoSaida(fallback.mode, dicio);
  if (dicio) return t(dicio, 'ajustes.saida.fallback', { causa, modo });
  return `${causa} Reproduzindo em modo ${modo}.`;
}

export function descreverErroDeSaida(erro: unknown, dicio?: Dicionario): string {
  if (typeof erro === 'object' && erro !== null) {
    const mensagem = (erro as { message?: unknown }).message;
    if (typeof mensagem === 'string' && mensagem.trim().length > 0) {
      return mensagem;
    }
  }
  return texto(dicio, 'ajustes.saida.erro', 'Não foi possível falar com a saída de áudio.');
}
