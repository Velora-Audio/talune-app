import { beforeEach, describe, expect, it, vi } from 'vitest';

const { invoke, listen } = vi.hoisted(() => ({ invoke: vi.fn(), listen: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke }));
vi.mock('@tauri-apps/api/event', () => ({ listen }));

import {
  downloadsList,
  downloadsRemove,
  libraryHistory,
  libraryPlaylists,
  libraryQuery,
  libraryRecentAlbums,
  libraryRecents,
  libraryRemove,
  librarySave,
  libraryStats,
  librarySync,
  onLibraryHistoryChanged,
  onLibraryRecentsChanged,
  queuePlayList,
} from './commands';

describe('wrappers da biblioteca', () => {
  beforeEach(() => {
    invoke.mockReset();
    listen.mockReset();
  });

  it('consulta por kind, sort e pagina 1:1', async () => {
    invoke.mockResolvedValue({ items: [], total: 0 });

    await libraryQuery({ kind: 'albums', limit: 50, offset: 100, sort: 'release' });

    expect(invoke).toHaveBeenCalledWith('library_query', {
      kind: 'albums',
      limit: 50,
      offset: 100,
      sort: 'release',
    });
  });

  it('sem limite nem sort deixa o core decidir', async () => {
    invoke.mockResolvedValue({ items: [], total: 0 });

    await libraryQuery({ kind: 'tracks' });

    expect(invoke).toHaveBeenCalledWith('library_query', {
      kind: 'tracks',
      limit: null,
      offset: 0,
      sort: null,
    });
  });

  it('lista os baixados sem paginar no cliente', async () => {
    invoke.mockResolvedValue({ items: [], total: 0 });

    await expect(downloadsList()).resolves.toEqual({ items: [], total: 0 });
    expect(invoke).toHaveBeenCalledTimes(1);
    expect(invoke).toHaveBeenCalledWith('downloads_list');
  });

  it('remove o baixado pelo track_id numérico do contrato', async () => {
    invoke.mockResolvedValue({ trackId: 9001, removed: true });

    await expect(downloadsRemove(9001)).resolves.toEqual({ trackId: 9001, removed: true });
    expect(invoke).toHaveBeenCalledWith('downloads_remove', { trackId: 9001 });
  });

  it('salva e remove 1:1 com o tipo e o id, devolvendo o estado do core', async () => {
    invoke.mockResolvedValueOnce({ kind: 'track', id: '7', saved: true });
    invoke.mockResolvedValueOnce({ kind: 'track', id: '7', saved: false });

    const salvo = await librarySave('track', '7');
    const removido = await libraryRemove('track', '7');

    expect(invoke).toHaveBeenNthCalledWith(1, 'library_save', { kind: 'track', id: '7' });
    expect(invoke).toHaveBeenNthCalledWith(2, 'library_remove', { kind: 'track', id: '7' });
    expect(salvo.saved).toBe(true);
    expect(removido.saved).toBe(false);
  });

  it('pagina o histórico por cursor sem interpretar o valor opaco', async () => {
    invoke.mockResolvedValue({ items: [], nextCursor: 'cursor:opaco' });

    await libraryHistory({ limit: 50, cursor: 'cursor:opaco' });

    expect(invoke).toHaveBeenCalledWith('library_history', {
      limit: 50,
      cursor: 'cursor:opaco',
    });
  });

  it('deixa o core aplicar os defaults do histórico e das adições', async () => {
    invoke.mockResolvedValue({ items: [], total: 0 });

    await libraryHistory();
    await libraryRecentAlbums();

    expect(invoke).toHaveBeenNthCalledWith(1, 'library_history', { limit: null, cursor: null });
    expect(invoke).toHaveBeenNthCalledWith(2, 'library_recent_albums', { limit: null, offset: 0 });
  });

  it('pagina as adições recentes por offset', async () => {
    invoke.mockResolvedValue({ items: [], total: 0 });

    await libraryRecentAlbums({ limit: 50, offset: 100 });

    expect(invoke).toHaveBeenCalledWith('library_recent_albums', { limit: 50, offset: 100 });
  });

  it('assina o evento de histórico sem payload de domínio', async () => {
    const parar = vi.fn();
    listen.mockResolvedValue(parar);
    const aoMudar = vi.fn();

    await onLibraryHistoryChanged(aoMudar);
    const callback = listen.mock.calls[0]?.[1] as ((evento: { payload: unknown }) => void) | undefined;
    callback?.({ payload: {} });

    expect(listen).toHaveBeenCalledWith('talune://library-history-changed', expect.any(Function));
    expect(aoMudar).toHaveBeenCalledTimes(1);
  });

  it('recentes mantêm o padrão de um dia e aceita limites explícitos', async () => {
    invoke.mockResolvedValue([]);

    await libraryRecents();
    await libraryRecents(7, 12);

    expect(invoke).toHaveBeenNthCalledWith(1, 'library_recents', { dayLimit: 1, entryLimit: 10 });
    expect(invoke).toHaveBeenNthCalledWith(2, 'library_recents', { dayLimit: 7, entryLimit: 12 });
  });

  it('assina a mudança dos recentes sem interpretar o payload', async () => {
    listen.mockResolvedValue(vi.fn());
    const aoMudar = vi.fn();

    await onLibraryRecentsChanged(aoMudar);
    const callback = listen.mock.calls[0]?.[1] as ((evento: { payload: unknown }) => void) | undefined;
    callback?.({ payload: {} });

    expect(listen).toHaveBeenCalledWith('talune://library-recents-changed', expect.any(Function));
    expect(aoMudar).toHaveBeenCalledTimes(1);
  });

  it('lê as playlists mais recentes para a barra', async () => {
    invoke.mockResolvedValue({ items: [{ id: 'pl-1' }], total: 1 });

    const itens = await libraryPlaylists();

    expect(invoke).toHaveBeenCalledWith('library_query', {
      kind: 'playlists',
      limit: 100,
      offset: 0,
      sort: 'added',
    });
    expect(itens).toHaveLength(1);
  });

  it('lê estatísticas sem parâmetro', async () => {
    invoke.mockResolvedValue({});

    await libraryStats();

    expect(invoke).toHaveBeenCalledWith('library_stats');
  });

  it('sincroniza com o modo pedido', async () => {
    invoke.mockResolvedValue({});

    await librarySync('full');

    expect(invoke).toHaveBeenCalledWith('library_sync', { mode: 'full' });
  });

  it('tocar lista repassa a origem da fila', async () => {
    invoke.mockResolvedValue({});

    await queuePlayList(['1', '2'], 1, { kind: 'library', title: 'Músicas' });

    expect(invoke).toHaveBeenCalledWith('queue_play_list', {
      trackIds: ['1', '2'],
      index: 1,
      source: { kind: 'library', title: 'Músicas' },
    });
  });

  it('sem origem envia nulos e não inventa source', async () => {
    invoke.mockResolvedValue({});

    await queuePlayList(['1'], 0);

    expect(invoke).toHaveBeenCalledWith('queue_play_list', {
      trackIds: ['1'],
      index: 0,
      source: null,
    });
  });
});
