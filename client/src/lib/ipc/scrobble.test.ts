import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const comandos = vi.hoisted(() => ({
  scrobbleStatus: vi.fn(),
  scrobbleEnabledGet: vi.fn(),
  scrobbleEnabledSet: vi.fn(),
  scrobbleLogin: vi.fn(),
  scrobbleComplete: vi.fn(),
  scrobbleLogout: vi.fn(),
}));

vi.mock('./commands', () => comandos);

type EstadoScrobble = typeof import('./scrobble.svelte').scrobble;

let scrobble: EstadoScrobble;

beforeEach(async () => {
  for (const comando of Object.values(comandos)) comando.mockReset();
  vi.resetModules();
  vi.useFakeTimers();
  ({ scrobble } = await import('./scrobble.svelte'));
});

afterEach(() => {
  vi.useRealTimers();
  scrobble.pararConfirmacao();
});

describe('scrobble', () => {
  it('começa desligado, desconectado e disponível até o core dizer', () => {
    expect(scrobble.conectado).toBe(false);
    expect(scrobble.habilitado).toBe(false);
    expect(scrobble.disponivel).toBe(true);
    expect(scrobble.loginId).toBeNull();
  });

  it('carrega estado e opt-in uma vez só', async () => {
    comandos.scrobbleStatus.mockResolvedValue({ connected: true, username: 'ouvinte', pending: 2, enabled: true });
    comandos.scrobbleEnabledGet.mockResolvedValue({ enabled: true });

    await scrobble.carregar();
    await scrobble.carregar();

    expect(scrobble.conectado).toBe(true);
    expect(scrobble.usuario).toBe('ouvinte');
    expect(scrobble.pendentes).toBe(2);
    expect(scrobble.habilitado).toBe(true);
    expect(comandos.scrobbleStatus).toHaveBeenCalledTimes(1);
  });

  it('capability ausente marca indisponível em vez de quebrar a tela', async () => {
    comandos.scrobbleStatus.mockRejectedValue({ code: 'unsupported_method' });
    comandos.scrobbleEnabledGet.mockResolvedValue({ enabled: false });

    await expect(scrobble.carregar()).rejects.toEqual({ code: 'unsupported_method' });
    expect(scrobble.disponivel).toBe(false);
  });

  it('o interruptor segue o caminho do core', async () => {
    comandos.scrobbleEnabledSet.mockResolvedValue({ enabled: true });

    expect(await scrobble.definirHabilitado(true)).toBe(true);
    expect(comandos.scrobbleEnabledSet).toHaveBeenCalledWith(true);
    expect(scrobble.habilitado).toBe(true);

    comandos.scrobbleEnabledSet.mockRejectedValue(new Error('falhou'));
    expect(await scrobble.definirHabilitado(false)).toBe(false);
    expect(scrobble.habilitado).toBe(true);
    expect(scrobble.erro).not.toBeNull();
  });

  it('conectar guarda o login e conclui quando a sessão chega', async () => {
    comandos.scrobbleLogin.mockResolvedValue({ loginId: 'abc123', expiresIn: 300 });
    comandos.scrobbleComplete
      .mockRejectedValueOnce({ code: 'unauthorized', retryable: true })
      .mockResolvedValueOnce({ connected: true, username: 'ouvinte', pending: 0, enabled: true });

    expect(await scrobble.conectar()).toBe(true);
    expect(scrobble.loginId).toBe('abc123');
    expect(scrobble.aguardando).toBe(true);

    await vi.advanceTimersByTimeAsync(5000);
    expect(scrobble.conectado).toBe(false);

    await vi.advanceTimersByTimeAsync(5000);
    expect(scrobble.conectado).toBe(true);
    expect(scrobble.usuario).toBe('ouvinte');
    expect(scrobble.aguardando).toBe(false);
  });

  it('desconectar limpa a sessão no core e no estado', async () => {
    comandos.scrobbleLogout.mockResolvedValue({ connected: false, username: null, pending: 0, enabled: true });

    expect(await scrobble.desconectar()).toBe(true);
    expect(comandos.scrobbleLogout).toHaveBeenCalledTimes(1);
    expect(scrobble.conectado).toBe(false);
    expect(scrobble.usuario).toBeNull();
  });

  it('atualizarStatus refresca pendentes e usuário na troca de faixa', async () => {
    comandos.scrobbleStatus.mockResolvedValue({ connected: true, username: 'ouvinte', pending: 1, enabled: true });
    comandos.scrobbleEnabledGet.mockResolvedValue({ enabled: true });
    await scrobble.carregar();

    comandos.scrobbleStatus.mockResolvedValue({ connected: true, username: 'ouvinte', pending: 3, enabled: true });
    await scrobble.atualizarStatus();

    expect(comandos.scrobbleStatus).toHaveBeenCalledTimes(2);
    expect(scrobble.pendentes).toBe(3);
    expect(scrobble.conectado).toBe(true);
  });

  it('atualizarStatus desconectado limpa usuário sem perder o opt-in', async () => {
    comandos.scrobbleStatus.mockResolvedValue({ connected: true, username: 'ouvinte', pending: 1, enabled: true });
    comandos.scrobbleEnabledGet.mockResolvedValue({ enabled: true });
    await scrobble.carregar();

    comandos.scrobbleStatus.mockResolvedValue({ connected: false, username: null, pending: 0, enabled: true });
    await scrobble.atualizarStatus();

    expect(scrobble.conectado).toBe(false);
    expect(scrobble.usuario).toBeNull();
    expect(scrobble.habilitado).toBe(true);
  });

  it('atualizarStatus recusa de contrato marca indisponível e falha comum fica silenciosa', async () => {
    comandos.scrobbleStatus.mockRejectedValue({ code: 'unsupported_method' });

    await scrobble.atualizarStatus();

    expect(scrobble.disponivel).toBe(false);

    comandos.scrobbleStatus.mockRejectedValue(new Error('timeout'));
    await scrobble.atualizarStatus();

    expect(scrobble.erro).toBeNull();
  });
});
