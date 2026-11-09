import { beforeEach, describe, expect, it, vi } from 'vitest';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke }));
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn() }));

import {
  libraryQuery,
  libraryStats,
  librarySync,
  queuePlayList,
} from './commands';

describe('wrappers da biblioteca', () => {
  beforeEach(() => {
    invoke.mockReset();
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
      sourceKind: 'library',
      sourceTitle: 'Músicas',
    });
  });

  it('sem origem envia nulos e não inventa source', async () => {
    invoke.mockResolvedValue({});

    await queuePlayList(['1'], 0);

    expect(invoke).toHaveBeenCalledWith('queue_play_list', {
      trackIds: ['1'],
      index: 0,
      sourceKind: null,
      sourceTitle: null,
    });
  });
});
