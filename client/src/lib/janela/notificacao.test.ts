import { beforeEach, describe, expect, it, vi } from 'vitest';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import {
  autostart,
  autostartLigado,
  definirAutostart,
  notificarTroca,
  permissaoNotificacao,
} from './notificacao.svelte';

describe('notificacao', () => {
  beforeEach(() => {
    invoke.mockReset();
    autostart.ligado = false;
    autostart.erro = false;
  });

  it('lê o autostart pelo comando do plugin', async () => {
    invoke.mockResolvedValue(true);

    await expect(autostartLigado()).resolves.toBe(true);
    expect(invoke).toHaveBeenCalledWith('plugin:autostart|is_enabled');
  });

  it('liga e desliga o autostart pelos comandos do plugin', async () => {
    invoke.mockResolvedValue(undefined);

    await definirAutostart(true);
    await definirAutostart(false);

    expect(invoke).toHaveBeenNthCalledWith(1, 'plugin:autostart|enable');
    expect(invoke).toHaveBeenNthCalledWith(2, 'plugin:autostart|disable');
  });

  it('o estado do autostart carrega, define e sinaliza erro', async () => {
    invoke.mockResolvedValue(true);

    await autostart.carregar();

    expect(autostart.ligado).toBe(true);
    expect(autostart.erro).toBe(false);

    invoke.mockResolvedValue(undefined);

    expect(await autostart.definir(false)).toBe(true);
    expect(autostart.ligado).toBe(false);

    invoke.mockRejectedValueOnce(new Error('falhou'));

    expect(await autostart.definir(true)).toBe(false);
    expect(autostart.erro).toBe(true);
  });

  it('lê a permissão de notificação pelo comando do plugin', async () => {
    invoke.mockResolvedValue(true);

    await expect(permissaoNotificacao()).resolves.toBe(true);
    expect(invoke).toHaveBeenCalledWith('plugin:notification|is_permission_granted');
  });

  it('a troca de faixa vira toast com título, artista e capa', async () => {
    invoke.mockResolvedValue(undefined);

    await notificarTroca({ titulo: 'Maré Alta', artista: 'Vidro', capa: 'talune-cover://x' });

    expect(invoke).toHaveBeenCalledWith('plugin:notification|notify', {
      options: { title: 'Maré Alta', body: 'Vidro', icon: 'talune-cover://x' },
    });
  });

  it('sem artista nem capa o toast leva só o título', async () => {
    invoke.mockResolvedValue(undefined);

    await notificarTroca({ titulo: 'Maré Alta' });

    expect(invoke).toHaveBeenCalledWith('plugin:notification|notify', {
      options: { title: 'Maré Alta', body: undefined, icon: undefined },
    });
  });
});
