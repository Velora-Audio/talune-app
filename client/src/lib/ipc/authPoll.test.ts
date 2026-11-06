import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { INTERVALO_POLL_MINIMO_MS, iniciarPollDeStatus, intervaloPoll } from './authPoll';
import type { AuthStatus } from './types';

function status(signedIn = false): AuthStatus {
  return { signedIn, displayName: null };
}

describe('intervalo do poll', () => {
  it('nunca desce abaixo do mínimo', () => {
    expect(INTERVALO_POLL_MINIMO_MS).toBe(2_000);
    expect(intervaloPoll(0)).toBe(2_000);
    expect(intervaloPoll(1)).toBe(2_000);
    expect(intervaloPoll(-4)).toBe(2_000);
    expect(intervaloPoll(Number.NaN)).toBe(2_000);
  });

  it('usa o intervalo do desafio quando ele é maior', () => {
    expect(intervaloPoll(2)).toBe(2_000);
    expect(intervaloPoll(3)).toBe(3_000);
    expect(intervaloPoll(5.9)).toBe(5_000);
  });
});

describe('poll de status do login', () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it('espera um intervalo antes da primeira consulta e repete', async () => {
    const consultar = vi.fn().mockResolvedValue(status());
    const poll = iniciarPollDeStatus({
      intervaloSegundos: 0,
      consultar,
      aoStatus: () => {},
      aoFalhar: () => {},
      encerrar: () => false,
    });

    expect(consultar).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(1_999);
    expect(consultar).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(1);
    expect(consultar).toHaveBeenCalledTimes(1);
    await vi.advanceTimersByTimeAsync(2_000);
    expect(consultar).toHaveBeenCalledTimes(2);

    poll.parar();
  });

  it('entrega cada status recebido', async () => {
    const visto: AuthStatus[] = [];
    const poll = iniciarPollDeStatus({
      intervaloSegundos: 5,
      consultar: vi.fn().mockResolvedValue(status(false)),
      aoStatus: (atual) => visto.push(atual),
      aoFalhar: () => {},
      encerrar: () => false,
    });

    await vi.advanceTimersByTimeAsync(5_000);
    await vi.advanceTimersByTimeAsync(5_000);

    expect(visto).toHaveLength(2);
    expect(visto[0]?.signedIn).toBe(false);

    poll.parar();
  });

  it('para sozinho quando o status é logado', async () => {
    const consultar = vi.fn().mockResolvedValue(status(true));
    const aoStatus = vi.fn();
    const poll = iniciarPollDeStatus({
      intervaloSegundos: 2,
      consultar,
      aoStatus: (atual) => {
        aoStatus(atual);
        if (atual.signedIn) poll.parar();
      },
      aoFalhar: () => {},
      encerrar: () => false,
    });

    await vi.advanceTimersByTimeAsync(2_000);
    expect(aoStatus).toHaveBeenCalledTimes(1);

    await vi.advanceTimersByTimeAsync(30_000);
    expect(consultar).toHaveBeenCalledTimes(1);

    poll.parar();
  });

  it('para sem consultar quando o desafio já encerrou', async () => {
    const consultar = vi.fn().mockResolvedValue(status());
    const poll = iniciarPollDeStatus({
      intervaloSegundos: 2,
      consultar,
      aoStatus: () => {},
      aoFalhar: () => {},
      encerrar: () => true,
    });

    await vi.advanceTimersByTimeAsync(10_000);

    expect(consultar).not.toHaveBeenCalled();
    expect(vi.getTimerCount()).toBe(0);

    poll.parar();
  });

  it('para no erro e avisa uma única vez', async () => {
    const erro = { code: 'engine_timeout', message: 'x', retryable: true };
    const consultar = vi.fn().mockRejectedValue(erro);
    const aoFalhar = vi.fn();

    const poll = iniciarPollDeStatus({
      intervaloSegundos: 2,
      consultar,
      aoStatus: () => {},
      aoFalhar,
      encerrar: () => false,
    });

    await vi.advanceTimersByTimeAsync(2_000);
    expect(aoFalhar).toHaveBeenCalledTimes(1);
    expect(aoFalhar).toHaveBeenCalledWith(erro);

    await vi.advanceTimersByTimeAsync(30_000);
    expect(consultar).toHaveBeenCalledTimes(1);

    poll.parar();
  });

  it('não sobrepõe consultas lentas', async () => {
    const pendentes: Array<(atual: AuthStatus) => void> = [];
    const consultar = vi.fn().mockImplementation(
      () => new Promise<AuthStatus>((resolve) => {
        pendentes.push(resolve);
      }),
    );
    const poll = iniciarPollDeStatus({
      intervaloSegundos: 2,
      consultar,
      aoStatus: () => {},
      aoFalhar: () => {},
      encerrar: () => false,
    });

    await vi.advanceTimersByTimeAsync(2_000);
    expect(consultar).toHaveBeenCalledTimes(1);

    await vi.advanceTimersByTimeAsync(20_000);
    expect(consultar).toHaveBeenCalledTimes(1);

    pendentes.shift()?.(status(false));
    await vi.advanceTimersByTimeAsync(0);
    await vi.advanceTimersByTimeAsync(2_000);
    expect(consultar).toHaveBeenCalledTimes(2);

    poll.parar();
  });

  it('parar cancela o próximo ciclo', async () => {
    const consultar = vi.fn().mockResolvedValue(status());
    const poll = iniciarPollDeStatus({
      intervaloSegundos: 2,
      consultar,
      aoStatus: () => {},
      aoFalhar: () => {},
      encerrar: () => false,
    });

    await vi.advanceTimersByTimeAsync(2_000);
    expect(consultar).toHaveBeenCalledTimes(1);

    poll.parar();
    await vi.advanceTimersByTimeAsync(60_000);

    expect(consultar).toHaveBeenCalledTimes(1);
    expect(vi.getTimerCount()).toBe(0);
  });
});
