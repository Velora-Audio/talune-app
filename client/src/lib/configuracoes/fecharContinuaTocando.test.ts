import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const comandos = vi.hoisted(() => ({
  janelaFecharOcultaGet: vi.fn(),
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

async function carregarModulo(valores: Record<string, string> = {}): Promise<void> {
  vi.resetModules();
  armazem = armazemFalso(valores);
  vi.stubGlobal('localStorage', armazem);
  ({ fecharContinuaTocando } = await import('./fecharContinuaTocando.svelte'));
}

beforeEach(async () => {
  comandos.janelaFecharOcultaGet.mockReset();
  comandos.janelaFecharOcultaSet.mockReset();
  await carregarModulo();
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe('fechar continua tocando', () => {
  it('nasce desligado sem consultar o shell', () => {
    expect(fecharContinuaTocando.ligado).toBe(false);
    expect(fecharContinuaTocando.erro).toBe(false);
    expect(comandos.janelaFecharOcultaGet).not.toHaveBeenCalled();
  });

  it('carregar lê a verdade do shell', async () => {
    comandos.janelaFecharOcultaGet.mockResolvedValue({ oculta: true });

    await fecharContinuaTocando.carregar();

    expect(comandos.janelaFecharOcultaGet).toHaveBeenCalledTimes(1);
    expect(fecharContinuaTocando.ligado).toBe(true);
    expect(fecharContinuaTocando.erro).toBe(false);
  });

  it('carregar com o shell desligado mantém desligado', async () => {
    comandos.janelaFecharOcultaGet.mockResolvedValue({ oculta: false });

    await fecharContinuaTocando.carregar();

    expect(fecharContinuaTocando.ligado).toBe(false);
    expect(comandos.janelaFecharOcultaSet).not.toHaveBeenCalled();
  });

  it('carregar sem shell marca erro e não inventa escolha', async () => {
    comandos.janelaFecharOcultaGet.mockRejectedValue({ code: 'engine_unavailable' });

    await fecharContinuaTocando.carregar();

    expect(fecharContinuaTocando.ligado).toBe(false);
    expect(fecharContinuaTocando.erro).toBe(true);
  });

  it('migra o valor antigo do localStorage quando o shell está desligado', async () => {
    await carregarModulo({ [CHAVE]: 'ligado' });
    comandos.janelaFecharOcultaGet.mockResolvedValue({ oculta: false });
    comandos.janelaFecharOcultaSet.mockResolvedValue({ oculta: true });

    await fecharContinuaTocando.carregar();

    expect(comandos.janelaFecharOcultaSet).toHaveBeenCalledWith(true);
    expect(fecharContinuaTocando.ligado).toBe(true);
    expect(armazem.getItem(CHAVE)).toBeNull();
  });

  it('não migra quando o shell já está ligado', async () => {
    await carregarModulo({ [CHAVE]: 'ligado' });
    comandos.janelaFecharOcultaGet.mockResolvedValue({ oculta: true });

    await fecharContinuaTocando.carregar();

    expect(comandos.janelaFecharOcultaSet).not.toHaveBeenCalled();
    expect(fecharContinuaTocando.ligado).toBe(true);
    expect(armazem.getItem(CHAVE)).toBeNull();
  });

  it('localStorage desligado não liga a preferência', async () => {
    await carregarModulo({ [CHAVE]: 'desligado' });
    comandos.janelaFecharOcultaGet.mockResolvedValue({ oculta: false });

    await fecharContinuaTocando.carregar();

    expect(fecharContinuaTocando.ligado).toBe(false);
    expect(comandos.janelaFecharOcultaSet).not.toHaveBeenCalled();
  });

  it('ligar manda a escolha ao shell', async () => {
    comandos.janelaFecharOcultaSet.mockResolvedValue({ oculta: true });

    expect(await fecharContinuaTocando.definir(true)).toBe(true);

    expect(comandos.janelaFecharOcultaSet).toHaveBeenCalledWith(true);
    expect(fecharContinuaTocando.ligado).toBe(true);
    expect(fecharContinuaTocando.erro).toBe(false);
  });

  it('desligar manda a escolha ao shell', async () => {
    comandos.janelaFecharOcultaGet.mockResolvedValue({ oculta: true });
    comandos.janelaFecharOcultaSet.mockResolvedValue({ oculta: false });
    await fecharContinuaTocando.carregar();

    expect(await fecharContinuaTocando.definir(false)).toBe(true);

    expect(comandos.janelaFecharOcultaSet).toHaveBeenCalledWith(false);
    expect(fecharContinuaTocando.ligado).toBe(false);
  });

  it('o shell recusando reverte a escolha e marca erro', async () => {
    comandos.janelaFecharOcultaSet.mockRejectedValue({ code: 'engine_unavailable' });

    expect(await fecharContinuaTocando.definir(true)).toBe(false);

    expect(fecharContinuaTocando.ligado).toBe(false);
    expect(fecharContinuaTocando.erro).toBe(true);
  });

  it('sincronizar relê o estado do shell', async () => {
    comandos.janelaFecharOcultaGet.mockResolvedValue({ oculta: true });

    await fecharContinuaTocando.sincronizar();

    expect(comandos.janelaFecharOcultaGet).toHaveBeenCalledTimes(1);
    expect(fecharContinuaTocando.ligado).toBe(true);
    expect(fecharContinuaTocando.erro).toBe(false);
  });
});
