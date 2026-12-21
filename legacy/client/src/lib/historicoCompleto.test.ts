import { describe, expect, it, vi } from 'vitest';
import { HistoricoCompleto, LIMITE_PAGINA_HISTORICO } from './historicoCompleto.svelte';
import type { LibraryHistoryEntry, LibraryHistoryPage, LibraryHistoryParams } from './ipc/types';

function execucao(playId: number): LibraryHistoryEntry {
  return {
    playId,
    trackId: String(1000 + playId),
    title: `Faixa ${playId}`,
    artist: 'Íris Cobalto',
    album: null,
    albumId: null,
    imageId: null,
    durationMs: 200_000,
    playedAt: 1_000_000 - playId,
  };
}

function pagina(ids: number[], nextCursor: string | null): LibraryHistoryPage {
  return { items: ids.map(execucao), nextCursor };
}

function adiado<T>() {
  let resolver: (valor: T) => void = () => undefined;
  let rejeitar: (motivo: unknown) => void = () => undefined;
  const promessa = new Promise<T>((resolve, reject) => {
    resolver = resolve;
    rejeitar = reject;
  });
  return { promessa, resolver, rejeitar };
}

function criar(...respostas: Array<LibraryHistoryPage | Error>) {
  const listar = vi.fn((_params?: LibraryHistoryParams) => {
    const resposta = respostas.shift();
    if (resposta === undefined) return Promise.reject(new Error('sem resposta'));
    return resposta instanceof Error ? Promise.reject(resposta) : Promise.resolve(resposta);
  });
  return { historico: new HistoricoCompleto({ listar }), listar };
}

describe('HistoricoCompleto', () => {
  it('a primeira página pede o limite fixo sem cursor e guarda o next_cursor opaco', async () => {
    const { historico, listar } = criar(pagina([3, 2, 1], 'c:2'));

    await historico.carregarPrimeira();

    expect(listar).toHaveBeenCalledWith({ limit: LIMITE_PAGINA_HISTORICO });
    expect(historico.entradas.map((entrada) => entrada.playId)).toEqual([3, 2, 1]);
    expect(historico.cursor).toBe('c:2');
    expect(historico.temMais).toBe(true);
    expect(historico.carregando).toBe(false);
    expect(historico.erro).toBeNull();
  });

  it('carregar mais continua pelo cursor e acrescenta no fim, sem duplicar execução', async () => {
    const { historico, listar } = criar(pagina([3, 2], 'c:2'), pagina([2, 1], null));
    await historico.carregarPrimeira();

    await historico.carregarMais();

    expect(listar).toHaveBeenLastCalledWith({ limit: LIMITE_PAGINA_HISTORICO, cursor: 'c:2' });
    expect(historico.entradas.map((entrada) => entrada.playId)).toEqual([3, 2, 1]);
    expect(historico.temMais).toBe(false);
  });

  it('sem next_cursor não há mais e carregar mais não chama o core', async () => {
    const { historico, listar } = criar(pagina([1], null));
    await historico.carregarPrimeira();

    await historico.carregarMais();

    expect(listar).toHaveBeenCalledTimes(1);
  });

  it('vazio honesto: página sem itens', async () => {
    const { historico } = criar(pagina([], null));

    await historico.carregarPrimeira();

    expect(historico.entradas).toEqual([]);
    expect(historico.erro).toBeNull();
    expect(historico.temMais).toBe(false);
  });

  it('falha na primeira página vira erro, sem lista, e tentar de novo recupera', async () => {
    const { historico } = criar(new Error('banco indisponível'), pagina([1], null));

    await historico.carregarPrimeira();
    expect(historico.erro).toContain('banco indisponível');
    expect(historico.entradas).toEqual([]);

    await historico.carregarPrimeira();
    expect(historico.erro).toBeNull();
    expect(historico.entradas).toHaveLength(1);
  });

  it('engine indisponível marca offline', async () => {
    const { historico, listar } = criar();
    listar.mockRejectedValueOnce({ code: 'engine_unavailable', message: 'engine_unavailable' });

    await historico.carregarPrimeira();

    expect(historico.offline).toBe(true);
  });

  it('falha ao carregar mais guarda o erro separado e mantém o que já estava na tela', async () => {
    const { historico } = criar(pagina([2, 1], 'c:1'), new Error('timeout'), pagina([0], null));
    await historico.carregarPrimeira();

    await historico.carregarMais();

    expect(historico.erroMais).toContain('timeout');
    expect(historico.erro).toBeNull();
    expect(historico.entradas).toHaveLength(2);
    expect(historico.temMais).toBe(true);

    await historico.carregarMais();
    expect(historico.erroMais).toBeNull();
    expect(historico.entradas).toHaveLength(3);
  });

  it('carregar mais em voo não dispara de novo', async () => {
    const segunda = adiado<LibraryHistoryPage>();
    const { historico, listar } = criar(pagina([2], 'c:1'));
    await historico.carregarPrimeira();
    listar.mockReturnValueOnce(segunda.promessa);

    const primeiroClique = historico.carregarMais();
    const segundoClique = historico.carregarMais();
    segunda.resolver(pagina([1], null));
    await Promise.all([primeiroClique, segundoClique]);

    expect(listar).toHaveBeenCalledTimes(2);
    expect(historico.entradas).toHaveLength(2);
  });

  it('resposta antiga não sobrescreve uma recarga mais nova', async () => {
    const antiga = adiado<LibraryHistoryPage>();
    const nova = adiado<LibraryHistoryPage>();
    const { historico, listar } = criar();
    listar.mockReturnValueOnce(antiga.promessa).mockReturnValueOnce(nova.promessa);

    const a = historico.carregarPrimeira();
    const b = historico.carregarPrimeira();
    nova.resolver(pagina([9], null));
    await b;
    antiga.resolver(pagina([1], null));
    await a;

    expect(historico.entradas.map((entrada) => entrada.playId)).toEqual([9]);
  });

  it('unauthorized vira codigo, sem inventar mensagem', async () => {
    const { historico, listar } = criar();
    listar.mockRejectedValueOnce({ code: 'unauthorized', message: 'unauthorized' });

    await historico.carregarPrimeira();

    expect(historico.codigo).toBe('unauthorized');
  });

  it('resposta ok limpa o codigo da consulta anterior', async () => {
    const { historico, listar } = criar(pagina([1], null));
    listar.mockRejectedValueOnce({ code: 'unauthorized', message: 'unauthorized' });

    await historico.carregarPrimeira();
    await historico.carregarPrimeira();

    expect(historico.codigo).toBeNull();
    expect(historico.erro).toBeNull();
  });
});
