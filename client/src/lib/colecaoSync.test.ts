import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { LibrarySync } from './ipc/types';
import { SincronizacaoColecao, colecaoSync } from './colecaoSync.svelte';

function resposta(extra: Partial<LibrarySync> = {}): LibrarySync {
  return { tracks: 3, albums: 2, artists: 1, playlists: 0, ...extra };
}

function adiado(): { promessa: Promise<LibrarySync>; resolver: (valor: LibrarySync) => void } {
  let resolver!: (valor: LibrarySync) => void;
  const promessa = new Promise<LibrarySync>((externo) => {
    resolver = externo;
  });
  return { promessa, resolver };
}

describe('estado inicial', () => {
  it('nasce desconhecido, sem resposta nem erro', () => {
    const sync = new SincronizacaoColecao({ sincronizar: async () => resposta() });

    expect(sync.estado).toBe('desconhecido');
    expect(sync.resposta).toBeNull();
    expect(sync.erro).toBeNull();
    expect(sync.exigeLogin).toBe(false);
    expect(sync.sincronizada).toBe(false);
  });

  it('o singleton compartilhado nasce desconhecido', () => {
    expect(colecaoSync.estado).toBe('desconhecido');
  });
});

describe('garantir', () => {
  it('pede library_sync full uma vez e guarda a resposta', async () => {
    const sincronizar = vi.fn(async () => resposta());
    const sync = new SincronizacaoColecao({ sincronizar });

    const resultado = await sync.garantir();

    expect(sincronizar).toHaveBeenCalledTimes(1);
    expect(sincronizar).toHaveBeenCalledWith('full');
    expect(resultado).toEqual(resposta());
    expect(sync.estado).toBe('sincronizado');
    expect(sync.resposta).toEqual(resposta());
    expect(sync.sincronizada).toBe(true);
  });

  it('chamadas concorrentes dividem o mesmo voo', async () => {
    const { promessa, resolver } = adiado();
    const sincronizar = vi.fn(() => promessa);
    const sync = new SincronizacaoColecao({ sincronizar });

    const primeira = sync.garantir();
    const segunda = sync.garantir();
    resolver(resposta());
    const [uma, outra] = await Promise.all([primeira, segunda]);

    expect(sincronizar).toHaveBeenCalledTimes(1);
    expect(uma).toEqual(resposta());
    expect(outra).toEqual(resposta());
    expect(sync.estado).toBe('sincronizado');
  });

  it('depois de sincronizado não pede de novo', async () => {
    const sincronizar = vi.fn(async () => resposta());
    const sync = new SincronizacaoColecao({ sincronizar });

    await sync.garantir();
    const resultado = await sync.garantir();

    expect(sincronizar).toHaveBeenCalledTimes(1);
    expect(resultado).toEqual(resposta());
  });

  it('falha vira estado honesto e não repete sozinha', async () => {
    const sincronizar = vi.fn(async () => {
      throw { code: 'internal', message: 'rede caiu', retryable: true };
    });
    const sync = new SincronizacaoColecao({ sincronizar });

    const resultado = await sync.garantir();

    expect(resultado).toBeNull();
    expect(sync.estado).toBe('falha');
    expect(sync.erro).toBe('rede caiu');
    expect(sync.offline).toBe(false);
    expect(sync.exigeLogin).toBe(false);

    await sync.garantir();
    expect(sincronizar).toHaveBeenCalledTimes(1);
  });

  it('unauthorized vira convite de login, não erro vermelho', async () => {
    const sincronizar = vi.fn(async () => {
      throw { code: 'unauthorized', message: 'sessão necessária', retryable: false };
    });
    const sync = new SincronizacaoColecao({ sincronizar });

    await sync.garantir();

    expect(sync.estado).toBe('falha');
    expect(sync.exigeLogin).toBe(true);
    expect(sync.erro).toBe('sessão necessária');
  });

  it('engine indisponível marca offline', async () => {
    const sincronizar = vi.fn(async () => {
      throw { code: 'engine_unavailable', message: 'engine_unavailable: pipe fechou', retryable: true };
    });
    const sync = new SincronizacaoColecao({ sincronizar });

    await sync.garantir();

    expect(sync.estado).toBe('falha');
    expect(sync.offline).toBe(true);
    expect(sync.exigeLogin).toBe(false);
  });
});

describe('atualizar', () => {
  it('sempre pede de novo, mesmo depois de falha', async () => {
    const sincronizar = vi
      .fn<() => Promise<LibrarySync>>()
      .mockRejectedValueOnce({ code: 'internal', message: 'rede caiu', retryable: true })
      .mockResolvedValueOnce(resposta({ tracks: 9 }));
    const sync = new SincronizacaoColecao({ sincronizar });

    await sync.garantir();
    expect(sync.estado).toBe('falha');

    const resultado = await sync.atualizar();

    expect(sincronizar).toHaveBeenCalledTimes(2);
    expect(resultado).toEqual(resposta({ tracks: 9 }));
    expect(sync.estado).toBe('sincronizado');
    expect(sync.erro).toBeNull();
  });

  it('entra no voo em andamento em vez de duplicar', async () => {
    const { promessa, resolver } = adiado();
    const sincronizar = vi.fn(() => promessa);
    const sync = new SincronizacaoColecao({ sincronizar });

    const primeira = sync.atualizar();
    const segunda = sync.atualizar();
    resolver(resposta());
    await Promise.all([primeira, segunda]);

    expect(sincronizar).toHaveBeenCalledTimes(1);
  });
});

describe('cancelar', () => {
  it('desbloqueia quem espera e ignora a resposta tardia', async () => {
    const { promessa, resolver } = adiado();
    const sincronizar = vi.fn(() => promessa);
    const sync = new SincronizacaoColecao({ sincronizar });

    const espera = sync.garantir();
    expect(sync.estado).toBe('sincronizando');

    sync.cancelar();
    expect(sync.estado).toBe('desconhecido');

    resolver(resposta());
    const resultado = await espera;

    expect(resultado).toBeNull();
    expect(sync.estado).toBe('desconhecido');
    expect(sync.resposta).toBeNull();
  });

  it('fora de voo não faz nada', () => {
    const sync = new SincronizacaoColecao({ sincronizar: async () => resposta() });

    sync.cancelar();

    expect(sync.estado).toBe('desconhecido');
  });
});

describe('reiniciar', () => {
  it('limpa o estado da sessão anterior', async () => {
    const sincronizar = vi.fn(async () => resposta());
    const sync = new SincronizacaoColecao({ sincronizar });

    await sync.garantir();
    sync.reiniciar();

    expect(sync.estado).toBe('desconhecido');
    expect(sync.resposta).toBeNull();
    expect(sync.erro).toBeNull();
    expect(sync.exigeLogin).toBe(false);
  });
});

beforeEach(() => {
  colecaoSync.reiniciar();
});
