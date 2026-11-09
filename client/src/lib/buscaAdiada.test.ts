import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { ATRASO_BUSCA_MS, criarBuscaAdiada } from './buscaAdiada';

describe('criarBuscaAdiada', () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it('usa 650 ms de atraso por padrão', () => {
    expect(ATRASO_BUSCA_MS).toBe(650);
  });

  it('só aplica depois do atraso, com o último texto', () => {
    const aplicar = vi.fn();
    const busca = criarBuscaAdiada(aplicar);

    busca.agendar('b');
    vi.advanceTimersByTime(200);
    busca.agendar('be');
    vi.advanceTimersByTime(200);
    busca.agendar('bea');
    vi.advanceTimersByTime(ATRASO_BUSCA_MS - 1);
    expect(aplicar).not.toHaveBeenCalled();

    vi.advanceTimersByTime(1);
    expect(aplicar).toHaveBeenCalledTimes(1);
    expect(aplicar).toHaveBeenCalledWith('bea');
  });

  it('aplicarJa aplica na hora e descarta o que estava agendado', () => {
    const aplicar = vi.fn();
    const busca = criarBuscaAdiada(aplicar);

    busca.agendar('be');
    busca.aplicarJa('beatles');
    vi.advanceTimersByTime(ATRASO_BUSCA_MS * 2);

    expect(aplicar).toHaveBeenCalledTimes(1);
    expect(aplicar).toHaveBeenCalledWith('beatles');
  });

  it('descarregar aplica o pendente uma vez e não faz nada sem pendente', () => {
    const aplicar = vi.fn();
    const busca = criarBuscaAdiada(aplicar);

    busca.descarregar();
    expect(aplicar).not.toHaveBeenCalled();

    busca.agendar('abba');
    busca.descarregar();
    busca.descarregar();
    vi.advanceTimersByTime(ATRASO_BUSCA_MS * 2);

    expect(aplicar).toHaveBeenCalledTimes(1);
    expect(aplicar).toHaveBeenCalledWith('abba');
  });

  it('cancelar descarta o pendente', () => {
    const aplicar = vi.fn();
    const busca = criarBuscaAdiada(aplicar);

    busca.agendar('abba');
    busca.cancelar();
    vi.advanceTimersByTime(ATRASO_BUSCA_MS * 2);

    expect(aplicar).not.toHaveBeenCalled();
  });
});
