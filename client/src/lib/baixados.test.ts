import { beforeEach, describe, expect, it, vi } from 'vitest';
import { Baixados, idBaixadoParaRemocao } from './baixados.svelte';
import type { LibraryItem, LibraryPage } from './ipc/types';

function item(extra: Partial<LibraryItem> = {}): LibraryItem {
  return {
    type: 'track',
    id: '9001',
    title: 'Fio de Luz',
    subtitle: 'Íris Cobalto',
    imageId: 'alb/fake-01',
    durationMs: 252_000,
    explicit: false,
    quality: 'LOSSLESS',
    qualityTier: null,
    releaseDate: null,
    itemCount: null,
    trackNumber: null,
    volumeNumber: null,
    artistId: 'fake-art-01',
    albumId: 'fake-alb-01',
    ...extra,
  };
}

function pagina(itens: LibraryItem[]): LibraryPage {
  return { items: itens, total: itens.length };
}

function deps(paginaInicial: LibraryItem[] = [item(), item({ id: '9002', title: 'Horizonte' })]) {
  return {
    listar: vi.fn(async () => pagina(paginaInicial)),
    remover: vi.fn(async () => ({ trackId: 9001, removed: true })),
  };
}

describe('id do baixado para remoção', () => {
  it('aceita só inteiro positivo do contrato', () => {
    expect(idBaixadoParaRemocao('9001')).toBe(9001);
    expect(idBaixadoParaRemocao('abc')).toBeNull();
    expect(idBaixadoParaRemocao('')).toBeNull();
    expect(idBaixadoParaRemocao('0')).toBeNull();
    expect(idBaixadoParaRemocao('-7')).toBeNull();
    expect(idBaixadoParaRemocao('9.5')).toBeNull();
  });
});

describe('baixados', () => {
  beforeEach(() => {
    vi.restoreAllMocks();
  });

  it('carrega a lista real do shell', async () => {
    const dependencias = deps();
    const estado = new Baixados(dependencias);

    await estado.carregar();

    expect(dependencias.listar).toHaveBeenCalledTimes(1);
    expect(estado.itens.map((faixa) => faixa.id)).toEqual(['9001', '9002']);
    expect(estado.total).toBe(2);
    expect(estado.erro).toBeNull();
    expect(estado.carregando).toBe(false);
  });

  it('falha de carga marca erro e disponibilidade', async () => {
    const dependencias = deps();
    dependencias.listar.mockRejectedValueOnce({ code: 'engine_unavailable', message: 'caiu' });
    const estado = new Baixados(dependencias);

    await estado.carregar();

    expect(estado.itens).toEqual([]);
    expect(estado.erro).toBe('caiu');
    expect(estado.offline).toBe(true);
  });

  it('sem sessão marca login em vez de erro', async () => {
    const dependencias = deps();
    dependencias.listar.mockRejectedValueOnce({ code: 'unauthorized', message: 'entre' });
    const estado = new Baixados(dependencias);

    await estado.carregar();

    expect(estado.exigeLogin).toBe(true);
    expect(estado.erro).toBeNull();
  });

  it('remove pelo id numérico e atualiza lista e total', async () => {
    const dependencias = deps();
    const estado = new Baixados(dependencias);
    await estado.carregar();

    const ok = await estado.remover('9001');

    expect(ok).toBe(true);
    expect(dependencias.remover).toHaveBeenCalledWith(9001);
    expect(estado.itens.map((faixa) => faixa.id)).toEqual(['9002']);
    expect(estado.total).toBe(1);
    expect(estado.removendo).toBeNull();
  });

  it('id fora do contrato não chama o shell', async () => {
    const dependencias = deps();
    const estado = new Baixados(dependencias);
    await estado.carregar();

    await expect(estado.remover('abc')).resolves.toBe(false);

    expect(dependencias.remover).not.toHaveBeenCalled();
    expect(estado.itens).toHaveLength(2);
  });

  it('shell dizendo que não removeu mantém o item', async () => {
    const dependencias = deps();
    dependencias.remover.mockResolvedValueOnce({ trackId: 9001, removed: false });
    const estado = new Baixados(dependencias);
    await estado.carregar();

    await expect(estado.remover('9001')).resolves.toBe(false);

    expect(estado.itens).toHaveLength(2);
    expect(estado.total).toBe(2);
  });

  it('falha de remoção marca erro e mantém o item', async () => {
    const dependencias = deps();
    dependencias.remover.mockRejectedValueOnce({ code: 'x', message: 'rede caiu' });
    const estado = new Baixados(dependencias);
    await estado.carregar();

    await expect(estado.remover('9001')).resolves.toBe(false);

    expect(estado.itens).toHaveLength(2);
    expect(estado.erro).toBe('rede caiu');
  });

  it('segunda remoção espera a primeira terminar', async () => {
    const dependencias = deps();
    let liberar!: () => void;
    dependencias.remover.mockReturnValueOnce(
      new Promise((resolver) => {
        liberar = () => resolver({ trackId: 9001, removed: true });
      }),
    );
    const estado = new Baixados(dependencias);
    await estado.carregar();

    const primeira = estado.remover('9001');
    await expect(estado.remover('9002')).resolves.toBe(false);
    liberar();
    await expect(primeira).resolves.toBe(true);

    expect(dependencias.remover).toHaveBeenCalledTimes(1);
  });

  it('reiniciar limpa tudo', async () => {
    const dependencias = deps();
    const estado = new Baixados(dependencias);
    await estado.carregar();
    await estado.remover('9001');

    estado.reiniciar();

    expect(estado.itens).toEqual([]);
    expect(estado.total).toBe(0);
    expect(estado.erro).toBeNull();
    expect(estado.exigeLogin).toBe(false);
  });
});
