import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const { invoke, listen } = vi.hoisted(() => ({ invoke: vi.fn(), listen: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke }));
vi.mock('@tauri-apps/api/event', () => ({ listen }));

import { accentDoSistema } from '../configuracoes/preferenciaLocal.svelte';
import {
  aplicarAccent,
  carregarAccent,
  ligarAccentSistema,
  onAccent,
  reaplicarAccent,
  VARIAVEL_ACCENT,
} from './accent';

type Tratador = (evento: { payload: string | null }) => void;

function tratadorDeAccent(): Tratador {
  const chamada = listen.mock.calls[0] as [string, Tratador] | undefined;
  if (!chamada) throw new Error('sem assinatura de accent');
  return chamada[1];
}

function raizFalsa() {
  const propriedades = new Map<string, string>();
  return {
    propriedades,
    setProperty(nome: string, valor: string) {
      propriedades.set(nome, valor);
    },
    removeProperty(nome: string) {
      propriedades.delete(nome);
    },
  };
}

describe('accent do sistema na raiz do documento', () => {
  beforeEach(() => {
    invoke.mockReset();
    listen.mockReset();
    listen.mockResolvedValue(() => undefined);
  });

  afterEach(() => {
    accentDoSistema.definir(true);
  });

  it('escreve a cor do shell na variável do documento', () => {
    const raiz = raizFalsa();

    expect(aplicarAccent(raiz, '#007AFF')).toBe(true);
    expect(raiz.propriedades.get(VARIAVEL_ACCENT)).toBe('#007AFF');
  });

  it('remove a variável quando o shell não tem accent legível', () => {
    const raiz = raizFalsa();
    raiz.setProperty(VARIAVEL_ACCENT, '#007AFF');

    expect(aplicarAccent(raiz, null)).toBe(false);
    expect(raiz.propriedades.has(VARIAVEL_ACCENT)).toBe(false);
  });

  it('trata string vazia como ausência de accent', () => {
    const raiz = raizFalsa();

    expect(aplicarAccent(raiz, '')).toBe(false);
    expect(raiz.propriedades.has(VARIAVEL_ACCENT)).toBe(false);
  });

  it('lê o accent do shell na inicialização', async () => {
    const raiz = raizFalsa();
    invoke.mockResolvedValue('#FF375F');

    await carregarAccent(raiz);

    expect(invoke).toHaveBeenCalledWith('accent_sistema');
    expect(raiz.propriedades.get(VARIAVEL_ACCENT)).toBe('#FF375F');
  });

  it('mantém o accent do design quando o shell devolve nulo', async () => {
    const raiz = raizFalsa();
    invoke.mockResolvedValue(null);

    await carregarAccent(raiz);

    expect(raiz.propriedades.has(VARIAVEL_ACCENT)).toBe(false);
  });

  it('escuta a família talune://accent', async () => {
    const recebido = vi.fn();

    await onAccent(recebido);

    expect(listen).toHaveBeenCalledWith('talune://accent', expect.any(Function));

    const tratar = tratadorDeAccent();
    tratar({ payload: '#30D158' });

    expect(recebido).toHaveBeenCalledWith('#30D158');
  });

  it('aplica a reemissão do shell enquanto o app está aberto', async () => {
    const raiz = raizFalsa();
    invoke.mockResolvedValue(null);

    await ligarAccentSistema(raiz);

    const tratar = tratadorDeAccent();
    tratar({ payload: '#BF5AF2' });

    expect(raiz.propriedades.get(VARIAVEL_ACCENT)).toBe('#BF5AF2');
  });

  it('volta ao accent do design quando o sistema entra no modo automático', async () => {
    const raiz = raizFalsa();
    invoke.mockResolvedValue('#007AFF');

    await ligarAccentSistema(raiz);

    expect(raiz.propriedades.get(VARIAVEL_ACCENT)).toBe('#007AFF');

    tratadorDeAccent()({ payload: null });

    expect(raiz.propriedades.has(VARIAVEL_ACCENT)).toBe(false);
  });

  it('com o interruptor desligado a leitura inicial não escreve a variável', async () => {
    const raiz = raizFalsa();
    invoke.mockResolvedValue('#FF375F');
    accentDoSistema.definir(false);

    await carregarAccent(raiz);

    expect(raiz.propriedades.has(VARIAVEL_ACCENT)).toBe(false);
  });

  it('com o interruptor desligado a reemissão do shell é ignorada', async () => {
    const raiz = raizFalsa();
    invoke.mockResolvedValue(null);
    accentDoSistema.definir(false);

    await ligarAccentSistema(raiz);
    tratadorDeAccent()({ payload: '#BF5AF2' });

    expect(raiz.propriedades.has(VARIAVEL_ACCENT)).toBe(false);
  });

  it('desligar remove a variável aplicada e ligar devolve a última cor do sistema', async () => {
    const raiz = raizFalsa();
    invoke.mockResolvedValue('#30D158');
    await ligarAccentSistema(raiz);
    expect(raiz.propriedades.get(VARIAVEL_ACCENT)).toBe('#30D158');

    accentDoSistema.definir(false);
    expect(reaplicarAccent(raiz)).toBe(false);
    expect(raiz.propriedades.has(VARIAVEL_ACCENT)).toBe(false);

    tratadorDeAccent()({ payload: '#BF5AF2' });
    expect(raiz.propriedades.has(VARIAVEL_ACCENT)).toBe(false);

    accentDoSistema.definir(true);
    expect(reaplicarAccent(raiz)).toBe(true);
    expect(raiz.propriedades.get(VARIAVEL_ACCENT)).toBe('#BF5AF2');
  });

  it('sem shell, cai no accent do design sem quebrar a partida', async () => {
    const raiz = raizFalsa();
    raiz.setProperty(VARIAVEL_ACCENT, '#007AFF');
    invoke.mockRejectedValue(new Error('sem ipc'));

    await expect(ligarAccentSistema(raiz)).resolves.toBeUndefined();

    expect(raiz.propriedades.has(VARIAVEL_ACCENT)).toBe(false);
  });
});
