import { beforeEach, describe, expect, it, vi } from 'vitest';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke }));
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn() }));

import { authAutorizarEmbutido, authCancelarEmbutido, authComplete, authCompleteColado, authLogin, authLogout, authStatus } from './commands';

describe('wrappers de auth', () => {
  beforeEach(() => {
    invoke.mockReset();
    invoke.mockResolvedValue(undefined);
  });

  it('status chama só o comando tipado', async () => {
    invoke.mockResolvedValue({ signedIn: false, displayName: null });

    await expect(authStatus()).resolves.toEqual({ signedIn: false, displayName: null });
    expect(invoke).toHaveBeenCalledTimes(1);
    expect(invoke).toHaveBeenCalledWith('auth_status');
  });

  it('login sem fluxo envia nulo e deixa o shell decidir', async () => {
    await authLogin();

    expect(invoke).toHaveBeenCalledWith('auth_login', { flow: null });
  });

  it('login repassa o fluxo escolhido como texto', async () => {
    await authLogin({ flow: 'external' });

    expect(invoke).toHaveBeenCalledWith('auth_login', { flow: 'external' });
  });

  it('complete mapeia os campos do contrato', async () => {
    await authComplete({ loginId: 'login-1', callbackUrl: 'https://127.0.0.1/cb' });

    expect(invoke).toHaveBeenCalledWith('auth_complete', {
      loginId: 'login-1',
      callbackUrl: 'https://127.0.0.1/cb',
    });
  });

  it('logout não envia payload', async () => {
    await authLogout();

    expect(invoke).toHaveBeenCalledWith('auth_logout');
  });

  it('complete colado envia só o login_id para o shell ler a área de transferência', async () => {
    await authCompleteColado('login-1');

    expect(invoke).toHaveBeenCalledWith('auth_complete_colado', { loginId: 'login-1' });
  });

  it('autorizar embutido envia login, endereço e prazo como campos do comando', async () => {
    await authAutorizarEmbutido({
      loginId: 'login-1',
      verificationUri: 'https://login.tidal.com/authorize',
      expiresIn: 300,
    });

    expect(invoke).toHaveBeenCalledWith('auth_autorizar_embutido', {
      loginId: 'login-1',
      verificationUri: 'https://login.tidal.com/authorize',
      expiresIn: 300,
    });
  });

  it('cancelar embutido chama o comando de janela sem payload', async () => {
    await authCancelarEmbutido();

    expect(invoke).toHaveBeenCalledTimes(1);
    expect(invoke).toHaveBeenCalledWith('auth_cancelar_embutido');
  });
});
