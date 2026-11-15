import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const comandos = vi.hoisted(() => ({
  janelaFecharOcultaSet: vi.fn(),
}));

vi.mock('../ipc/commands', () => comandos);

type Preferencia = typeof import('./fecharContinuaTocando.svelte').fecharContinuaTocando;

let fecharContinuaTocando: Preferencia;

const CHAVE = 'talune.fechar-continua-tocando';

function armazemFalso(valores: Record<string, string> = {}): Storage {
  const dados = new Map(Object.entries(valores));
  return {
    getItem: (chave: string) => dados.get(chave) ?? null,
    setItem: (chave: string, valor: string) => {
      dados.set(chave, valor);
    },
    removeItem: (chave: string) => {
      dados.delete(chave);
    },
    clear: () => {
      dados.clear();
    },
    key: (indice: number) => [...dados.keys()][indice] ?? null,
    get length() {
      return dados.size;
    },
  } as Storage;
}

let armazem: Storage;

beforeEach(async () => {
  comandos.janelaFecharOcultaSet.mockReset();
  vi.resetModules();
  armazem = armazemFalso();
  vi.stubGlobal('localStorage', armazem);
  ({ fecharContinuaTocando } = await import('./fecharContinuaTocando.svelte'));
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe('fechar continua tocando', () => {
  it('nasce desligado sem preferência gravada', () => {
    expect(fecharContinuaTocando.ligado).toBe(false);
    expect(fecharContinuaTocando.erro).toBe(false);
  });

  it('nasce com a preferência gravada', async () => {
    vi.resetModules();
    armazem = armazemFalso({ [CHAVE]: 'ligado' });
    vi.stubGlobal('localStorage', armazem);
    ({ fecharContinuaTocando } = await import('./fecharContinuaTocando.svelte'));

    expect(fecharContinuaTocando.ligado).toBe(true);
  });

  it('ligar grava a escolha e manda o estado ao shell', async () => {
    comandos.janelaFecharOcultaSet.mockResolvedValue({ oculta: true });

    expect(await fecharContinuaTocando.definir(true)).toBe(true);

    expect(comandos.janelaFecharOcultaSet).toHaveBeenCalledWith(true);
    expect(armazem.getItem(CHAVE)).toBe('ligado');
    expect(fecharContinuaTocando.ligado).toBe(true);
  });

  it('desligar grava a escolha e manda o estado ao shell', async () => {
    armazem.setItem(CHAVE, 'ligado');
    await vi.resetModules();
    armazem = armazemFalso({ [CHAVE]: 'ligado' });
    vi.stubGlobal('localStorage', armazem);
    ({ fecharContinuaTocando } = await import('./fecharContinuaTocando.svelte'));
    comandos.janelaFecharOcultaSet.mockResolvedValue({ oculta: false });

    expect(await fecharContinuaTocando.definir(false)).toBe(true);

    expect(comandos.janelaFecharOcultaSet).toHaveBeenCalledWith(false);
    expect(armazem.getItem(CHAVE)).toBe('desligado');
    expect(fecharContinuaTocando.ligado).toBe(false);
  });

  it('o shell recusando reverte a escolha e marca erro', async () => {
    comandos.janelaFecharOcultaSet.mockRejectedValue({ code: 'engine_unavailable' });

    expect(await fecharContinuaTocando.definir(true)).toBe(false);

    expect(fecharContinuaTocando.ligado).toBe(false);
    expect(fecharContinuaTocando.erro).toBe(true);
    expect(armazem.getItem(CHAVE)).toBe('desligado');
  });

  it('sincronizar repõe o estado do shell sem mudar a escolha', async () => {
    armazem.setItem(CHAVE, 'ligado');
    await vi.resetModules();
    armazem = armazemFalso({ [CHAVE]: 'ligado' });
    vi.stubGlobal('localStorage', armazem);
    ({ fecharContinuaTocando } = await import('./fecharContinuaTocando.svelte'));
    comandos.janelaFecharOcultaSet.mockResolvedValue({ oculta: true });

    await fecharContinuaTocando.sincronizar();

    expect(comandos.janelaFecharOcultaSet).toHaveBeenCalledWith(true);
    expect(fecharContinuaTocando.ligado).toBe(true);
    expect(fecharContinuaTocando.erro).toBe(false);
  });

  it('sincronizar sem shell marca erro e mantém a escolha', async () => {
    comandos.janelaFecharOcultaSet.mockRejectedValue(new Error('shell'));

    await fecharContinuaTocando.sincronizar();

    expect(fecharContinuaTocando.ligado).toBe(false);
    expect(fecharContinuaTocando.erro).toBe(true);
  });
});
