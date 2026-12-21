import { beforeEach, describe, expect, it, vi } from 'vitest';

const { invoke, listen } = vi.hoisted(() => ({ invoke: vi.fn(), listen: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke }));
vi.mock('@tauri-apps/api/event', () => ({ listen, emit: vi.fn() }));

import {
  onUpdaterStatus,
  updaterAdiar,
  updaterAutoGet,
  updaterAutoSet,
  updaterBaixarInstalar,
  updaterEstado,
  updaterInstalar,
  updaterReiniciar,
  updaterVerificar,
} from './commands';
import { Atualizador } from './atualizador.svelte';
import type { UpdaterEstado } from './types';

beforeEach(() => {
  invoke.mockReset();
});

function estado(parcial: Partial<UpdaterEstado> = {}): UpdaterEstado {
  return {
    fase: 'ocioso',
    versao: null,
    notas: null,
    progresso: null,
    erro: null,
    automatico: true,
    ...parcial,
  };
}

function deps(parcial: Record<string, unknown> = {}) {
  return {
    ler: vi.fn(async () => estado()),
    verificar: vi.fn(async () => estado()),
    baixar: vi.fn(async () => estado()),
    instalar: vi.fn(async () => estado()),
    reiniciar: vi.fn(async () => undefined),
    adiar: vi.fn(async () => estado()),
    definirAuto: vi.fn(async (automatico: boolean) => ({ automatico })),
    assinar: vi.fn(async (_aoMudar: (e: UpdaterEstado) => void) => () => {}),
    ...parcial,
  };
}

describe('atualizador', () => {
  it('carrega o estado do shell uma vez', async () => {
    const d = deps({ ler: vi.fn(async () => estado({ fase: 'atualizado' })) });
    const alvo = new Atualizador(d);

    await alvo.carregar();
    await alvo.carregar();

    expect(alvo.fase).toBe('atualizado');
    expect(d.ler).toHaveBeenCalledTimes(1);
  });

  it('verificar aplica o estado e devolve sucesso sem erro', async () => {
    const d = deps({ verificar: vi.fn(async () => estado({ fase: 'disponivel', versao: '1.2.0' })) });
    const alvo = new Atualizador(d);

    expect(await alvo.verificar()).toBe(true);
    expect(alvo.fase).toBe('disponivel');
    expect(alvo.versao).toBe('1.2.0');
    expect(alvo.ocupado).toBe(false);
  });

  it('verificar com falha marca erro com o codigo do shell', async () => {
    const d = deps({
      verificar: vi.fn(async () => {
        throw { code: 'update_check_failed' };
      }),
    });
    const alvo = new Atualizador(d);

    expect(await alvo.verificar()).toBe(false);
    expect(alvo.fase).toBe('erro');
    expect(alvo.erroCodigo).toBe('update_check_failed');
    expect(alvo.ocupado).toBe(false);
  });

  it('baixar aplica pronto e adiar volta ao ocioso', async () => {
    const d = deps({
      baixar: vi.fn(async () => estado({ fase: 'pronto', versao: '1.2.0', progresso: 100 })),
      adiar: vi.fn(async () => estado({ fase: 'ocioso' })),
    });
    const alvo = new Atualizador(d);

    expect(await alvo.baixarInstalar()).toBe(true);
    expect(alvo.fase).toBe('pronto');
    expect(alvo.progresso).toBe(100);

    await alvo.adiar();
    expect(alvo.fase).toBe('ocioso');
  });

  it('instalar aplica reiniciar e reiniciar chama o shell', async () => {
    const d = deps({
      instalar: vi.fn(async () => estado({ fase: 'reiniciar', versao: '1.2.0', progresso: 100 })),
    });
    const alvo = new Atualizador(d);

    expect(await alvo.instalarAgora()).toBe(true);
    expect(alvo.fase).toBe('reiniciar');

    expect(await alvo.reiniciarAgora()).toBe(true);
    expect(d.reiniciar).toHaveBeenCalledTimes(1);
  });

  it('instalar com falha marca erro com o codigo do shell', async () => {
    const d = deps({
      instalar: vi.fn(async () => {
        throw { code: 'update_install_failed' };
      }),
    });
    const alvo = new Atualizador(d);

    expect(await alvo.instalarAgora()).toBe(false);
    expect(alvo.fase).toBe('erro');
    expect(alvo.erroCodigo).toBe('update_install_failed');
  });

  it('definirAutomatico grava a preferencia no shell', async () => {
    const d = deps();
    const alvo = new Atualizador(d);

    expect(await alvo.definirAutomatico(false)).toBe(true);
    expect(alvo.automatico).toBe(false);
    expect(d.definirAuto).toHaveBeenCalledWith(false);
  });

  it('evento do shell atualiza a fase sem chamar comando', async () => {
    const caixa: { ouvinte: ((e: UpdaterEstado) => void) | null } = { ouvinte: null };
    const d = deps({
      assinar: vi.fn(async (aoMudar: (e: UpdaterEstado) => void) => {
        caixa.ouvinte = aoMudar;
        return () => {};
      }),
    });
    const alvo = new Atualizador(d);
    alvo.assinar();

    await Promise.resolve();
    caixa.ouvinte?.(estado({ fase: 'baixando', versao: '1.2.0', progresso: 42 }));

    expect(alvo.fase).toBe('baixando');
    expect(alvo.progresso).toBe(42);
    expect(d.ler).not.toHaveBeenCalled();
  });

  it('chama os comandos 1:1 sem remontar campo', async () => {
    invoke.mockResolvedValue(estado({ fase: 'atualizado' }));
    await updaterEstado();
    expect(invoke).toHaveBeenCalledWith('updater_estado');

    invoke.mockResolvedValue(estado({ fase: 'disponivel' }));
    await updaterVerificar();
    expect(invoke).toHaveBeenCalledWith('updater_verificar');

    await updaterBaixarInstalar();
    expect(invoke).toHaveBeenCalledWith('updater_baixar_instalar');

    await updaterInstalar();
    expect(invoke).toHaveBeenCalledWith('updater_instalar');

    await updaterReiniciar();
    expect(invoke).toHaveBeenCalledWith('updater_reiniciar');

    await updaterAdiar();
    expect(invoke).toHaveBeenCalledWith('updater_adiar');

    invoke.mockResolvedValue({ automatico: true });
    await updaterAutoGet();
    expect(invoke).toHaveBeenCalledWith('updater_auto_get');

    invoke.mockResolvedValue({ automatico: false });
    await updaterAutoSet(false);
    expect(invoke).toHaveBeenCalledWith('updater_auto_set', { automatico: false });

    await onUpdaterStatus(() => {});
    expect(listen).toHaveBeenCalledWith('talune://updater-status', expect.any(Function));
  });
});
