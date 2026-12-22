import { describe, expect, it, vi } from 'vitest';
import { Salvos } from './salvos.svelte';
import type { LibrarySaveKind, LibrarySaveResult } from './ipc/types';

function resultado(tipo: LibrarySaveKind, id: string, saved: boolean): LibrarySaveResult {
  return { kind: tipo, id, saved };
}

function criar() {
  const salvar = vi.fn((tipo: LibrarySaveKind, id: string) =>
    Promise.resolve(resultado(tipo, id, true)),
  );
  const remover = vi.fn((tipo: LibrarySaveKind, id: string) =>
    Promise.resolve(resultado(tipo, id, false)),
  );
  return { salvos: new Salvos({ salvar, remover }), salvar, remover };
}

describe('estado salvo', () => {
  it('sem resposta do core usa a base da biblioteca', () => {
    const { salvos } = criar();

    expect(salvos.estado('track', '1', true)).toBe(true);
    expect(salvos.estado('track', '1', false)).toBe(false);
    expect(salvos.estado('track', '1')).toBe(false);
    expect(salvos.estado('track', '1', null)).toBe(false);
  });

  it('alternar um item salvo chama remove e guarda o saved devolvido pelo core', async () => {
    const { salvos, salvar, remover } = criar();

    const saved = await salvos.alternar('track', '1', true);

    expect(remover).toHaveBeenCalledWith('track', '1');
    expect(salvar).not.toHaveBeenCalled();
    expect(saved).toBe(false);
    expect(salvos.estado('track', '1', true)).toBe(false);
  });

  it('alternar um item não salvo chama save', async () => {
    const { salvos, salvar } = criar();

    const saved = await salvos.alternar('track', '2', false);

    expect(salvar).toHaveBeenCalledWith('track', '2');
    expect(saved).toBe(true);
    expect(salvos.estado('track', '2', false)).toBe(true);
  });

  it('a resposta do core vence a base nas chamadas seguintes', async () => {
    const { salvos, salvar, remover } = criar();

    await salvos.alternar('track', '3', false);
    await salvos.alternar('track', '3', false);

    expect(salvar).toHaveBeenCalledTimes(1);
    expect(remover).toHaveBeenCalledTimes(1);
    expect(salvos.estado('track', '3', false)).toBe(false);
  });

  it('tipos diferentes com o mesmo id não se misturam', async () => {
    const { salvos } = criar();

    await salvos.alternar('album', '9', false);

    expect(salvos.estado('album', '9')).toBe(true);
    expect(salvos.estado('track', '9')).toBe(false);
  });

  it('ignora um segundo clique enquanto o primeiro não voltou', async () => {
    let liberar: (valor: LibrarySaveResult) => void = () => {};
    const salvar = vi.fn(
      () =>
        new Promise<LibrarySaveResult>((resolver) => {
          liberar = resolver;
        }),
    );
    const remover = vi.fn();
    const salvos = new Salvos({ salvar, remover });

    const primeiro = salvos.alternar('track', '4', false);
    expect(salvos.pendente('track', '4')).toBe(true);
    expect(await salvos.alternar('track', '4', false)).toBeNull();

    liberar(resultado('track', '4', true));
    expect(await primeiro).toBe(true);
    expect(salvos.pendente('track', '4')).toBe(false);
    expect(salvar).toHaveBeenCalledTimes(1);
  });

  it('falha não altera o estado e expõe o erro', async () => {
    const salvar = vi.fn(() =>
      Promise.reject({ code: 'unauthorized', message: 'Entre para salvar.', retryable: false }),
    );
    const salvos = new Salvos({ salvar, remover: vi.fn() });

    const saved = await salvos.alternar('track', '5', false);

    expect(saved).toBeNull();
    expect(salvos.estado('track', '5', false)).toBe(false);
    expect(salvos.erro).toBe('Entre para salvar.');
    expect(salvos.pendente('track', '5')).toBe(false);
  });

  it('esquecer limpa respostas e erro', async () => {
    const { salvos } = criar();
    await salvos.alternar('track', '6', false);

    salvos.esquecer();

    expect(salvos.estado('track', '6', false)).toBe(false);
    expect(salvos.erro).toBeNull();
  });

  it('expõe o código do erro para a UI decidir entre convite e falha', async () => {
    const salvar = vi.fn(() =>
      Promise.reject({ code: 'unauthorized', message: 'sessão necessária', retryable: false }),
    );
    const salvos = new Salvos({ salvar, remover: vi.fn() });

    expect(await salvos.alternar('playlist', 'uuid-1', false)).toBeNull();
    expect(salvos.codigo).toBe('unauthorized');
  });

  it('limpa o código no sucesso e no esquecer', async () => {
    const salvar = vi.fn(() =>
      Promise.reject({ code: 'unauthorized', message: 'sessão necessária', retryable: false }),
    );
    const remover = vi.fn((tipo: LibrarySaveKind, id: string) =>
      Promise.resolve(resultado(tipo, id, false)),
    );
    const salvos = new Salvos({ salvar, remover });

    await salvos.alternar('playlist', 'uuid-1', false);
    expect(salvos.codigo).toBe('unauthorized');

    await salvos.alternar('playlist', 'uuid-1', true);
    expect(salvos.codigo).toBeNull();

    await salvos.alternar('playlist', 'uuid-2', false);
    salvos.esquecer();
    expect(salvos.codigo).toBeNull();
    expect(salvos.erro).toBeNull();
  });
});
