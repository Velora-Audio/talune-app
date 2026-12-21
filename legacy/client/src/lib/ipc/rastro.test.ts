import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke }));
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn(), emit: vi.fn() }));

import { clientInfo, traceUi } from './commands';
import {
  descreverAlvo,
  detalheSeguro,
  instalarRastro,
  rastroAtivo,
  registrarComando,
  textoSeguro,
  type DetalheRastro,
  type TipoRastro,
} from './rastro';

function janelaFalsa(hash = '#/home') {
  return Object.assign(new EventTarget(), { location: { hash } }) as unknown as Window;
}

function elementoFalso(atributos: Record<string, string>, texto: string) {
  const elemento = {
    tagName: 'BUTTON',
    textContent: texto,
    getAttribute: (nome: string) => atributos[nome] ?? null,
    closest: () => elemento,
  };
  return elemento;
}

describe('rastro', () => {
  const enviados: Array<{ tipo: TipoRastro; detalhe: DetalheRastro }> = [];
  const enviar = (tipo: TipoRastro, detalhe: DetalheRastro) => {
    enviados.push({ tipo, detalhe });
    return Promise.resolve();
  };
  let parar: (() => void) | null = null;

  beforeEach(() => {
    enviados.length = 0;
    invoke.mockReset();
  });

  afterEach(() => {
    parar?.();
    parar = null;
  });

  it('texto seguro corta em 60, junta espaço e descarta segredo provável', () => {
    expect(textoSeguro('  Tocar \n agora ')).toBe('Tocar agora');
    expect(textoSeguro('x'.repeat(90))).toHaveLength(60);
    for (const sujo of ['Bearer abc', 'https://cdn', '#/auth?code=1', 'meu TOKEN']) {
      expect(textoSeguro(sujo)).toBeNull();
    }
    expect(textoSeguro('')).toBeNull();
    expect(textoSeguro(null)).toBeNull();
  });

  it('detalhe seguro mantém escalar limpo e larga o resto', () => {
    expect(detalheSeguro({ a: 'ok', b: 3, c: false, d: null, e: undefined, f: 'http://x' })).toEqual({
      a: 'ok',
      b: 3,
      c: false,
    });
  });

  it('descreve o alvo pelo papel, rótulo, chave de foco e texto', () => {
    const alvo = elementoFalso(
      { role: 'slider', 'aria-label': 'Nível do volume', 'data-focus-key': 'tocador-volume' },
      'Volume 50%',
    );
    expect(descreverAlvo(alvo as unknown as EventTarget)).toEqual({
      tag: 'button',
      role: 'slider',
      label: 'Nível do volume',
      focus: 'tocador-volume',
      text: 'Volume 50%',
    });
    expect(descreverAlvo(null)).toEqual({});
  });

  it('desligado não registra nem embrulha comando', async () => {
    invoke.mockResolvedValue({ version: '0', plataforma: 'windows', material: null, trace: false });
    expect(rastroAtivo()).toBe(false);
    registrarComando('queue_play', 10, null);
    await clientInfo();
    expect(enviados).toEqual([]);
    expect(invoke).toHaveBeenCalledWith('client_info');
  });

  it('ligado registra clique, navegação, erro e rejeição com o hash atual', () => {
    const janela = janelaFalsa('#/library');
    parar = instalarRastro(janela, enviar);
    expect(rastroAtivo()).toBe(true);

    janela.dispatchEvent(new Event('click'));
    janela.dispatchEvent(new Event('hashchange'));
    janela.dispatchEvent(Object.assign(new Event('error'), { message: 'boom', lineno: 3, colno: 4 }));
    janela.dispatchEvent(
      Object.assign(new Event('unhandledrejection'), { reason: new Error('falhou em https://cdn/x') }),
    );

    expect(enviados.map((item) => item.tipo)).toEqual(['nav', 'click', 'nav', 'error', 'unhandledrejection']);
    expect(enviados[1]?.detalhe).toEqual({ hash: '#/library' });
    expect(enviados[3]?.detalhe).toEqual({ message: 'boom', line: 3, col: 4, hash: '#/library' });
    expect(enviados[4]?.detalhe).toEqual({ hash: '#/library' });
  });

  it('parar remove os ouvintes e desliga o rastro', () => {
    const janela = janelaFalsa();
    instalarRastro(janela, enviar)();
    janela.dispatchEvent(new Event('click'));
    expect(enviados.map((item) => item.tipo)).toEqual(['nav']);
    expect(rastroAtivo()).toBe(false);
  });

  it('comando ligado vira evento invoke com nome, duração e erro, sem parâmetro', async () => {
    parar = instalarRastro(janelaFalsa(), enviar);
    enviados.length = 0;
    invoke.mockResolvedValueOnce({ version: '0', plataforma: 'windows', material: null, trace: true });
    await clientInfo();
    invoke.mockRejectedValueOnce({ code: 'unavailable', message: 'pipe caiu', retryable: true });
    await expect(clientInfo()).rejects.toMatchObject({ code: 'unavailable' });

    expect(enviados).toHaveLength(2);
    expect(enviados[0]?.tipo).toBe('invoke');
    expect(enviados[0]?.detalhe).toMatchObject({ cmd: 'client_info', ok: true });
    expect(typeof enviados[0]?.detalhe.ms).toBe('number');
    expect(enviados[1]?.detalhe).toMatchObject({
      cmd: 'client_info',
      ok: false,
      code: 'unavailable',
      message: 'pipe caiu',
    });
  });

  it('trace_ui não se rastreia', async () => {
    parar = instalarRastro(janelaFalsa(), enviar);
    enviados.length = 0;
    invoke.mockResolvedValueOnce(undefined);
    await traceUi('click', { label: 'x' });
    expect(enviados).toEqual([]);
    expect(invoke).toHaveBeenCalledWith('trace_ui', { kind: 'click', detail: { label: 'x' } });
  });
});
