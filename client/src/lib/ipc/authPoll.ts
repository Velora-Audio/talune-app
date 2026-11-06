import type { AuthStatus } from './types';

export const INTERVALO_POLL_MINIMO_MS = 2_000;

export interface PollDeStatus {
  parar(): void;
}

export interface OpcoesPollStatus {
  intervaloSegundos: number;
  consultar: () => Promise<AuthStatus>;
  aoStatus: (status: AuthStatus) => void;
  aoFalhar: (erro: unknown) => void;
  encerrar: () => boolean;
}

export function intervaloPoll(intervaloSegundos: number): number {
  const segundos = Number.isFinite(intervaloSegundos) ? Math.trunc(intervaloSegundos) : 0;

  return Math.max(INTERVALO_POLL_MINIMO_MS, segundos * 1000);
}

export function iniciarPollDeStatus(opcoes: OpcoesPollStatus): PollDeStatus {
  let vivo = true;
  let timer: ReturnType<typeof setTimeout> | null = null;

  function parar(): void {
    vivo = false;
    if (timer !== null) {
      clearTimeout(timer);
      timer = null;
    }
  }

  function agendar(): void {
    if (!vivo) {
      return;
    }

    timer = setTimeout(() => {
      void consultar();
    }, intervaloPoll(opcoes.intervaloSegundos));
  }

  async function consultar(): Promise<void> {
    timer = null;
    if (!vivo) {
      return;
    }
    if (opcoes.encerrar()) {
      parar();
      return;
    }

    let atual: AuthStatus;
    try {
      atual = await opcoes.consultar();
    } catch (erro) {
      if (!vivo) {
        return;
      }
      parar();
      opcoes.aoFalhar(erro);
      return;
    }

    if (!vivo) {
      return;
    }

    opcoes.aoStatus(atual);
    agendar();
  }

  agendar();

  return { parar };
}
