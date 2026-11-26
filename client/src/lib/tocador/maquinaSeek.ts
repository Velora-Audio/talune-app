export const PASSO_SEEK = 0.0005;
export const ECO_FRACAO = 0.004;
export const ACOMODACAO_MS = 1500;
export const TEMPO_SEEK_MS = 2500;
export const INTERVALO_ENVIO_SEEK_MS = 200;

export type AcaoSeek =
  | { tipo: 'ignorar' }
  | { tipo: 'enviar'; segundos: number }
  | { tipo: 'adiar' };

export interface SeekPendente {
  alvoMs: number;
  pedidoEm: number;
  naoEnviado: boolean;
}

export interface ArmazemSeek {
  pendente: SeekPendente | null;
  ultimoEnvioEm: number | null;
}

export function criarArmazemSeek(): ArmazemSeek {
  return { pendente: null, ultimoEnvioEm: null };
}

function limitarFracao01(fracao: number): number {
  if (fracao <= 0) return 0;
  if (fracao >= 1) return 1;
  return fracao;
}

export function pedirSeek(
  armazem: ArmazemSeek,
  fracao: number,
  posicaoMs: number,
  duracaoMs: number,
  agoraMs: number,
): AcaoSeek {
  if (!(duracaoMs > 0) || !Number.isFinite(fracao)) return { tipo: 'ignorar' };
  const alvoMs = limitarFracao01(fracao) * duracaoMs;
  const pendente = armazem.pendente;
  if (pendente !== null && pendente.naoEnviado) {
    if (Math.abs(alvoMs - pendente.alvoMs) / duracaoMs <= ECO_FRACAO) {
      return { tipo: 'ignorar' };
    }
    armazem.pendente = { alvoMs, pedidoEm: agoraMs, naoEnviado: true };
    return { tipo: 'adiar' };
  }
  const exibidoMs = selecionarExibicaoMs(armazem, posicaoMs, duracaoMs, agoraMs);
  if (Math.abs(alvoMs - exibidoMs) / duracaoMs <= ECO_FRACAO) return { tipo: 'ignorar' };
  const ultimo = armazem.ultimoEnvioEm;
  if (ultimo === null || agoraMs - ultimo >= INTERVALO_ENVIO_SEEK_MS) {
    armazem.pendente = { alvoMs, pedidoEm: agoraMs, naoEnviado: false };
    armazem.ultimoEnvioEm = agoraMs;
    return { tipo: 'enviar', segundos: alvoMs / 1000 };
  }
  armazem.pendente = { alvoMs, pedidoEm: agoraMs, naoEnviado: true };
  return { tipo: 'adiar' };
}

export function seekDevido(armazem: ArmazemSeek, agoraMs: number): number | null {
  const pendente = armazem.pendente;
  if (pendente === null || !pendente.naoEnviado) return null;
  const ultimo = armazem.ultimoEnvioEm;
  if (ultimo !== null && agoraMs - ultimo < INTERVALO_ENVIO_SEEK_MS) return null;
  pendente.naoEnviado = false;
  armazem.ultimoEnvioEm = agoraMs;
  return pendente.alvoMs / 1000;
}

export function acomodarSeek(armazem: ArmazemSeek, posicaoMs: number): void {
  const pendente = armazem.pendente;
  if (pendente === null || pendente.naoEnviado) return;
  if (Math.abs(posicaoMs - pendente.alvoMs) <= ACOMODACAO_MS) {
    armazem.pendente = null;
  }
}

export function limparSeek(armazem: ArmazemSeek): void {
  armazem.pendente = null;
}

export function alvoSeekMs(armazem: ArmazemSeek, agoraMs: number): number | null {
  const pendente = armazem.pendente;
  if (pendente === null) return null;
  if (agoraMs - pendente.pedidoEm >= TEMPO_SEEK_MS) return null;
  return pendente.alvoMs;
}

export function temSeekNaoEnviado(armazem: ArmazemSeek): boolean {
  return armazem.pendente?.naoEnviado ?? false;
}

export function selecionarExibicaoMs(
  armazem: ArmazemSeek,
  posicaoMs: number,
  duracaoMs: number,
  agoraMs: number,
): number {
  const exibido = alvoSeekMs(armazem, agoraMs) ?? posicaoMs;
  if (!(duracaoMs > 0)) return exibido;
  if (exibido <= 0) return 0;
  return Math.min(exibido, duracaoMs);
}

export function selecionarFracao(exibicaoMs: number, duracaoMs: number): number {
  if (!(duracaoMs > 0) || !Number.isFinite(exibicaoMs)) return 0;
  if (exibicaoMs <= 0) return 0;
  if (exibicaoMs >= duracaoMs) return 1;
  return exibicaoMs / duracaoMs;
}
