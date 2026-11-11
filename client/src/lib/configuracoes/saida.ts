import type { OutputFallback } from '../ipc/types';

const CAUSAS: Record<string, string> = {
  device_busy: 'A saída exclusiva está em uso por outro processo.',
  format_unsupported: 'A saída não aceitou o formato pedido.',
  device_not_found: 'O dispositivo escolhido não foi encontrado.',
};

export function rotuloModoSaida(modo: string | null | undefined): string {
  if (modo === 'exclusive') return 'exclusivo';
  if (modo === 'shared') return 'compartilhado';
  return 'desconhecido';
}

export function textoFallbackSaida(fallback: OutputFallback | null | undefined): string | null {
  if (!fallback) return null;
  const causa = CAUSAS[fallback.code] ?? 'A saída não aceitou o modo pedido.';
  return `${causa} Reproduzindo em modo ${rotuloModoSaida(fallback.mode)}.`;
}

export function descreverErroDeSaida(erro: unknown): string {
  if (typeof erro === 'object' && erro !== null) {
    const mensagem = (erro as { message?: unknown }).message;
    if (typeof mensagem === 'string' && mensagem.trim().length > 0) {
      return mensagem;
    }
  }
  return 'Não foi possível falar com a saída de áudio.';
}
