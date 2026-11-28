import { describe, expect, it, vi } from 'vitest';
import { TocadosRecentemente } from './tocadosRecentemente.svelte';
import type { LibraryRecentDay, LibraryRecentEntry } from './ipc/types';

function entrada(sobras: Partial<LibraryRecentEntry>): LibraryRecentEntry {
  return {
    kind: 'album',
    title: 'Maré de Vidro',
    subtitle: 'Íris Cobalto',
    itemType: 'album',
    itemId: '10',
    imageId: 'alb/10',
    playCount: 0,
    lastPlayedAt: 1,
    ...sobras,
  };
}

function dia(...entradas: LibraryRecentEntry[]): LibraryRecentDay[] {
  return [{ date: '2026-11-10', entries: entradas }];
}

function adiado<T>() {
  let resolver: (valor: T) => void = () => undefined;
  const promessa = new Promise<T>((resolve) => {
    resolver = resolve;
  });
  return { promessa, resolver };
}

async function assentar(): Promise<void> {
  await Promise.resolve();
  await Promise.resolve();
}

function criar(inicial: LibraryRecentDay[] = []) {
  let aoMudar: () => void = () => undefined;
  const desinscrever = vi.fn<() => void>();
  const ler = vi.fn((_dias: number, _entradas: number) => Promise.resolve(inicial));
  const assinar = vi.fn<(handler: () => void) => Promise<() => void>>((handler) => {
    aoMudar = handler;
    return Promise.resolve(desinscrever);
  });
  return {
    tocados: new TocadosRecentemente({ ler, assinar }),
    ler,
    assinar,
    desinscrever,
    emitir: () => aoMudar(),
  };
}

describe('tocados recentemente na barra', () => {
  it('ao iniciar lê sete dias, doze entradas e assina a mudança dos recentes', async () => {
    const { tocados, ler, assinar } = criar(dia(entrada({})));

    tocados.iniciar();
    await assentar();

    expect(ler).toHaveBeenCalledWith(7, 12);
    expect(assinar).toHaveBeenCalledTimes(1);
    expect(tocados.itens.map((item) => item.id)).toEqual(['album:10']);
  });

  it('refaz a leitura quando o core avisa e mostra o item recém tocado no topo', async () => {
    const { tocados, ler, emitir } = criar(dia(entrada({ itemId: '10' })));
    tocados.iniciar();
    await assentar();
    ler.mockResolvedValueOnce(
      dia(entrada({ itemId: '20', title: 'Ponte Azul', playCount: 0 }), entrada({ itemId: '10' })),
    );

    emitir();
    await assentar();

    expect(ler).toHaveBeenCalledTimes(2);
    expect(tocados.itens.map((item) => item.id)).toEqual(['album:20', 'album:10']);
    expect(tocados.itens[0]?.rotulo).toBe('Ponte Azul');
  });

  it('sem sessão a lista some, a assinatura é desfeita e o evento não lê mais', async () => {
    const { tocados, ler, desinscrever, emitir } = criar(dia(entrada({})));
    tocados.iniciar();
    await assentar();

    tocados.parar();
    emitir();
    await assentar();

    expect(tocados.itens).toEqual([]);
    expect(desinscrever).toHaveBeenCalledTimes(1);
    expect(ler).toHaveBeenCalledTimes(1);
  });

  it('assinatura que chega depois de parar é desfeita na hora', async () => {
    const { tocados, assinar, desinscrever } = criar();
    const tardia = adiado<() => void>();
    assinar.mockReturnValueOnce(tardia.promessa);

    tocados.iniciar();
    tocados.parar();
    tardia.resolver(desinscrever);
    await assentar();

    expect(desinscrever).toHaveBeenCalledTimes(1);
  });

  it('resposta antiga não sobrescreve a mais nova', async () => {
    const { tocados, ler, emitir } = criar();
    const antiga = adiado<LibraryRecentDay[]>();
    const nova = adiado<LibraryRecentDay[]>();
    ler.mockReturnValueOnce(antiga.promessa).mockReturnValueOnce(nova.promessa);

    tocados.iniciar();
    emitir();
    nova.resolver(dia(entrada({ itemId: '20' })));
    await assentar();
    antiga.resolver(dia(entrada({ itemId: '10' })));
    await assentar();

    expect(tocados.itens.map((item) => item.id)).toEqual(['album:20']);
  });

  it('falha de leitura mantém o que já estava na lista, sem quebrar', async () => {
    const { tocados, ler, emitir } = criar(dia(entrada({})));
    tocados.iniciar();
    await assentar();
    ler.mockRejectedValueOnce(new Error('engine_unavailable'));

    emitir();
    await assentar();

    expect(tocados.itens.map((item) => item.id)).toEqual(['album:10']);
  });

  it('falha ao assinar não impede a primeira leitura', async () => {
    const { tocados, assinar } = criar(dia(entrada({})));
    assinar.mockRejectedValueOnce(new Error('listen indisponível'));

    tocados.iniciar();
    await assentar();

    expect(tocados.itens).toHaveLength(1);
  });
});
