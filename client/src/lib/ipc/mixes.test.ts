import { beforeEach, describe, expect, it, vi } from 'vitest';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import { collectionMixes } from './commands';

describe('wrappers de mixes', () => {
  beforeEach(() => {
    invoke.mockReset();
  });

  it('pede mixes com limite e cursor opaco 1:1', async () => {
    invoke.mockResolvedValue({ sections: [], images: null });

    await collectionMixes({ limit: 20, cursor: 'cur-mixes-2' });

    expect(invoke).toHaveBeenCalledWith('collection_mixes', {
      limit: 20,
      cursor: 'cur-mixes-2',
    });
  });

  it('deixa o core aplicar os defaults sem limite nem cursor', async () => {
    invoke.mockResolvedValue({ sections: [], images: null });

    await collectionMixes();

    expect(invoke).toHaveBeenCalledWith('collection_mixes', { limit: null, cursor: null });
  });

  it('cursor ausente vira nulo sem inventar paginacao', async () => {
    invoke.mockResolvedValue({ sections: [], images: null });

    await collectionMixes({ limit: 10 });

    expect(invoke).toHaveBeenCalledWith('collection_mixes', { limit: 10, cursor: null });
  });
});
