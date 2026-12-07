import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const { suggest } = vi.hoisted(() => ({ suggest: vi.fn() }));

vi.mock('../ipc/commands', () => ({ catalogSuggest: suggest }));

import { ATRASO_SUGESTOES_MS, rotaDaSugestao, Sugestoes } from './sugestoes.svelte';
import type { CatalogSuggestion } from '../ipc/types';

function sugestao(extra: Partial<CatalogSuggestion> = {}): CatalogSuggestion {
  return {
    kind: 'artist',
    id: 'art-1',
    title: 'Íris Cobalto',
    subtitle: 'Artista',
    ...extra,
  };
}

describe('rota da sugestão', () => {
  it('leva ao detalhe do tipo sugerido', () => {
    expect(rotaDaSugestao(sugestao())).toBe('/detail/art-1?tipo=artist');
    expect(rotaDaSugestao(sugestao({ kind: 'track', id: 'trk-9' }))).toBe(
      '/detail/trk-9?tipo=track',
    );
  });

  it('codifica id e tipo com espaço', () => {
    expect(rotaDaSugestao(sugestao({ id: 'a b' }))).toBe('/detail/a%20b?tipo=artist');
  });
});

describe('sugestões com debounce', () => {
  beforeEach(() => {
    vi.useFakeTimers();
    suggest.mockReset();
    suggest.mockResolvedValue([]);
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it('não sugere com termo curto e não chama o comando', async () => {
    const estado = new Sugestoes();

    estado.procurar('a');
    await vi.advanceTimersByTimeAsync(ATRASO_SUGESTOES_MS + 50);

    expect(suggest).not.toHaveBeenCalled();
    expect(estado.itens).toEqual([]);
    expect(estado.carregando).toBe(false);
  });

  it('dispara o suggest uma vez após o atraso e lista o retorno', async () => {
    const estado = new Sugestoes();
    suggest.mockResolvedValue([sugestao()]);

    estado.procurar('ír');
    estado.procurar('íri');
    expect(suggest).not.toHaveBeenCalled();

    await vi.advanceTimersByTimeAsync(ATRASO_SUGESTOES_MS);

    expect(suggest).toHaveBeenCalledTimes(1);
    expect(suggest).toHaveBeenCalledWith('íri');
    expect(estado.itens).toEqual([sugestao()]);
    expect(estado.carregando).toBe(false);
  });

  it('falha do comando esvazia a lista sem travar', async () => {
    const estado = new Sugestoes();
    suggest.mockRejectedValue(new Error('engine fora do ar'));

    estado.procurar('maré');
    await vi.advanceTimersByTimeAsync(ATRASO_SUGESTOES_MS);

    expect(estado.itens).toEqual([]);
    expect(estado.carregando).toBe(false);
  });

  it('limpar cancela o disparo pendente', async () => {
    const estado = new Sugestoes();

    estado.procurar('maré');
    estado.limpar();
    await vi.advanceTimersByTimeAsync(ATRASO_SUGESTOES_MS + 50);

    expect(suggest).not.toHaveBeenCalled();
    expect(estado.itens).toEqual([]);
  });
});
