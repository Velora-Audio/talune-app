import type { AuthChallenge, AuthStatus } from './types';

export type FluxoAuth = 'device' | 'external';
export type EstadoAuth = 'ocioso' | 'carregando' | 'pendente' | 'logado' | 'erro' | 'expirado';
export type CodigoErro =
  | 'invalid_request'
  | 'unsupported_capability'
  | 'engine_timeout'
  | 'auth_cancelled'
  | 'window_unavailable';

export const FLUXO_PADRAO: FluxoAuth = 'device';

export const INTERVALO_SONDA_PADRAO_S = 5;

const MENSAGEM_PADRAO = 'Não foi possível concluir o login. Tente novamente.';

export function estadoInicial(status: AuthStatus): EstadoAuth {
  return status.signedIn ? 'logado' : 'ocioso';
}

export function expirou(
  emitidoEm: number,
  desafio: AuthChallenge | null,
  agora: number,
): boolean {
  if (desafio === null) {
    return false;
  }

  return agora - emitidoEm >= desafio.expiresIn * 1000;
}

export function segundosRestantes(
  emitidoEm: number,
  desafio: AuthChallenge | null,
  agora: number,
): number {
  if (desafio === null) {
    return 0;
  }

  return Math.max(0, Math.ceil((emitidoEm + desafio.expiresIn * 1000 - agora) / 1000));
}

export function formatarPrazo(segundos: number): string {
  const total = Math.max(0, Math.trunc(segundos));
  const minutos = Math.floor(total / 60);
  const resto = total % 60;

  return `${minutos}:${String(resto).padStart(2, '0')}`;
}

export function estadoExibido(estado: EstadoAuth, venceu: boolean): EstadoAuth {
  return venceu && estado === 'pendente' ? 'expirado' : estado;
}

export function podeIniciar(estado: EstadoAuth, ocupada: boolean): boolean {
  return !ocupada && estado !== 'carregando' && estado !== 'logado';
}

export function intervaloSonda(desafio: AuthChallenge | null): number {
  const bruto = desafio?.interval;

  if (typeof bruto === 'number' && Number.isFinite(bruto) && bruto > 0) {
    return Math.trunc(bruto);
  }

  return INTERVALO_SONDA_PADRAO_S;
}

export function enderecoAutorizacaoDevice(desafio: AuthChallenge | null): string {
  if (desafio === null) {
    return '';
  }

  if (temCampo(desafio.verificationUriComplete)) {
    return (desafio.verificationUriComplete as string).trim();
  }

  return desafio.verificationUri ?? '';
}

export function podeDispositivo(
  fluxo: FluxoAuth,
  desafio: AuthChallenge | null,
  ocupada: boolean,
  venceu: boolean,
): boolean {
  return (
    fluxo === 'device' &&
    desafio !== null &&
    temCampo(desafio.userCode) &&
    temCampo(enderecoAutorizacaoDevice(desafio)) &&
    !ocupada &&
    !venceu
  );
}

export function podeCancelarDispositivo(
  fluxo: FluxoAuth,
  desafio: AuthChallenge | null,
  ocupada: boolean,
  venceu: boolean,
): boolean {
  return (
    fluxo === 'device' &&
    desafio !== null &&
    temCampo(desafio.loginId) &&
    !ocupada &&
    !venceu
  );
}

export function podeVerificar(
  desafio: AuthChallenge | null,
  ocupada: boolean,
  venceu: boolean,
): boolean {
  return (
    desafio !== null &&
    temCampo(desafio.verificationUri) &&
    !ocupada &&
    !venceu
  );
}

export function podeCompletar(
  fluxo: FluxoAuth,
  desafio: AuthChallenge | null,
  callbackUrl: string,
  ocupada: boolean,
  venceu: boolean,
): boolean {
  return (
    fluxo === 'external' &&
    desafio !== null &&
    temCampo(callbackUrl) &&
    temCampo(desafio.loginId) &&
    temCampo(desafio.verificationUri) &&
    !ocupada &&
    !venceu
  );
}

export function podeCompletarColado(
  fluxo: FluxoAuth,
  desafio: AuthChallenge | null,
  ocupada: boolean,
  venceu: boolean,
): boolean {
  return externalVivo(fluxo, desafio, ocupada, venceu);
}

export function podeAutorizarEmbutido(
  fluxo: FluxoAuth,
  desafio: AuthChallenge | null,
  ocupada: boolean,
  venceu: boolean,
): boolean {
  return externalVivo(fluxo, desafio, ocupada, venceu);
}

function externalVivo(
  fluxo: FluxoAuth,
  desafio: AuthChallenge | null,
  ocupada: boolean,
  venceu: boolean,
): boolean {
  return (
    fluxo === 'external' &&
    desafio !== null &&
    temCampo(desafio.loginId) &&
    temCampo(desafio.verificationUri) &&
    !ocupada &&
    !venceu
  );
}

export function temCampo(valor: string | null | undefined): boolean {
  return typeof valor === 'string' && valor.trim().length > 0;
}

function codigoDeErro(erro: unknown): CodigoErro | null {
  if (typeof erro !== 'object' || erro === null) {
    return null;
  }

  const codigo = (erro as { code?: unknown }).code;

  return typeof codigo === 'string' ? (codigo as CodigoErro) : null;
}

export function mensagemDeErro(erro: unknown): string {
  switch (codigoDeErro(erro)) {
    case 'invalid_request':
      return 'Os dados não foram aceitos. Confira o endereço de retorno e tente de novo.';
    case 'unsupported_capability':
      return 'Este tipo de login não está disponível nesta versão do app.';
    case 'engine_timeout':
      return 'O serviço de login não respondeu a tempo. Tente novamente.';
    case 'auth_cancelled':
      return 'A janela de autorização foi fechada. Abra a janela de novo ou use o navegador.';
    case 'window_unavailable':
      return 'Não foi possível abrir a janela de autorização. Copie o endereço e use o navegador.';
    default:
      return MENSAGEM_PADRAO;
  }
}
