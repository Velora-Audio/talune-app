import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const comandos = vi.hoisted(() => ({
  coverAnimatedGet: vi.fn(),
  coverAnimatedSet: vi.fn(),
}));

vi.mock('./commands', () => comandos);

type Preferencias = typeof import('./preferenciasDeCapa.svelte').preferenciasDeCapa;

let preferenciasDeCapa: Preferencias;

beforeEach(async () => {
  for (const comando of Object.values(comandos)) comando.mockReset();
  vi.resetModules();
  ({ preferenciasDeCapa } = await import('./preferenciasDeCapa.svelte'));
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe('preferenciasDeCapa', () => {
  it('começa sem verdade própria: o que o core não disse fica nulo', () => {
    expect(preferenciasDeCapa.animadas).toBeNull();
  });

  it('carrega a preferência de capa animada uma vez só', async () => {
    comandos.coverAnimatedGet.mockResolvedValue({ animated: false });

    await preferenciasDeCapa.carregar();
    await preferenciasDeCapa.carregar();

    expect(preferenciasDeCapa.animadas).toBe(false);
    expect(comandos.coverAnimatedGet).toHaveBeenCalledTimes(1);
  });

  it('sem resposta do core mantém nulo e permite tentar de novo', async () => {
    comandos.coverAnimatedGet.mockRejectedValue({ code: 'engine_unavailable' });
    await preferenciasDeCapa.carregar();

    expect(preferenciasDeCapa.animadas).toBeNull();

    comandos.coverAnimatedGet.mockResolvedValue({ animated: true });
    await preferenciasDeCapa.carregar();

    expect(preferenciasDeCapa.animadas).toBe(true);
  });

  it('o interruptor segue o caminho do core e limpa o erro anterior', async () => {
    preferenciasDeCapa.erro = 'antigo';
    comandos.coverAnimatedSet.mockResolvedValue({ animated: false });

    expect(await preferenciasDeCapa.definirAnimadas(false)).toBe(true);

    expect(comandos.coverAnimatedSet).toHaveBeenCalledWith(false);
    expect(preferenciasDeCapa.animadas).toBe(false);
    expect(preferenciasDeCapa.erro).toBeNull();

    comandos.coverAnimatedSet.mockRejectedValue(new Error('falhou'));
    expect(await preferenciasDeCapa.definirAnimadas(true)).toBe(false);
    expect(preferenciasDeCapa.animadas).toBe(false);
    expect(preferenciasDeCapa.erro).toBe('falhou');
  });

  it('só considera o movimento livre quando o sistema não pede redução', () => {
    const ouvintes = new Set<() => void>();
    const consulta = {
      matches: true,
      addEventListener: (_tipo: string, ouvinte: () => void) => ouvintes.add(ouvinte),
      removeEventListener: (_tipo: string, ouvinte: () => void) => ouvintes.delete(ouvinte),
    };
    const matchMedia = vi.fn(() => consulta);
    vi.stubGlobal('matchMedia', matchMedia);

    const parar = preferenciasDeCapa.observarMovimento();

    expect(matchMedia).toHaveBeenCalledWith('(prefers-reduced-motion: no-preference)');
    expect(preferenciasDeCapa.movimentoLivre).toBe(true);

    consulta.matches = false;
    for (const ouvinte of ouvintes) ouvinte();
    expect(preferenciasDeCapa.movimentoLivre).toBe(false);

    parar();
    expect(ouvintes.size).toBe(0);
  });

  it('sem matchMedia (SSR) não quebra e deixa o movimento como está', () => {
    vi.stubGlobal('matchMedia', undefined);

    const parar = preferenciasDeCapa.observarMovimento();

    expect(() => parar()).not.toThrow();
  });
});
