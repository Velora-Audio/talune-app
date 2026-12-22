import { readFileSync } from 'node:fs';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { ativarModoNavegador } from './ativar';

interface Internos {
  invoke?: unknown;
  callbacks?: unknown;
}

interface JanelaSimulada {
  __TAURI_INTERNALS__?: Internos;
}

function janelaCom(internos?: Internos): JanelaSimulada & Record<string, unknown> {
  return internos === undefined ? {} : { __TAURI_INTERNALS__: internos };
}

function internosDaJanela(): Internos | undefined {
  return (globalThis as { window?: JanelaSimulada }).window?.__TAURI_INTERNALS__;
}

afterEach(() => {
  vi.unstubAllGlobals();
});

describe('ativação do modo navegador', () => {
  it('só carrega o mock atrás da guarda de desenvolvimento', () => {
    const fonte = readFileSync(new URL('./ativar.ts', import.meta.url), 'utf8');
    const guarda = fonte.indexOf('import.meta.env.DEV');
    const mock = fonte.indexOf('@tauri-apps/api/mocks');

    expect(guarda).toBeGreaterThanOrEqual(0);
    expect(mock).toBeGreaterThan(guarda);
    expect(fonte).not.toContain("from '@tauri-apps/api/mocks'");
  });

  it('ativa e instala o invoke quando não há internals', async () => {
    vi.stubGlobal('window', janelaCom());

    await expect(ativarModoNavegador()).resolves.toBe(true);
    expect(internosDaJanela()?.invoke).toBeTypeOf('function');
  });

  it('não ativa quando o shell Tauri já está presente', async () => {
    const existentes: Internos = {};
    vi.stubGlobal('window', janelaCom(existentes));

    await expect(ativarModoNavegador()).resolves.toBe(false);
    expect(internosDaJanela()).toBe(existentes);
  });

  it('não ativa sem window', async () => {
    await expect(ativarModoNavegador()).resolves.toBe(false);
  });

  it('comando desconhecido rejeita no formato do shell', async () => {
    vi.stubGlobal('window', janelaCom());
    await ativarModoNavegador();

    const { invoke } = await import('@tauri-apps/api/core');

    await expect(invoke('comando_inexistente')).rejects.toMatchObject({
      code: 'comando_desconhecido',
      retryable: false,
    });
  });
});
