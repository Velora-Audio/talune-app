import { beforeEach, describe, expect, it, vi } from 'vitest';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import { collectionFeed } from './commands';

describe('wrapper do feed', () => {
  beforeEach(() => {
    invoke.mockReset();
  });

  it('pede o feed com limite opaco 1:1', async () => {
    invoke.mockResolvedValue({ entries: [], unseenTotal: 0 });

    await collectionFeed({ limit: 50 });

    expect(invoke).toHaveBeenCalledWith('collection_feed', { limit: 50 });
  });

  it('deixa o core aplicar o default sem limite', async () => {
    invoke.mockResolvedValue({ entries: [], unseenTotal: 0 });

    await collectionFeed();

    expect(invoke).toHaveBeenCalledWith('collection_feed', { limit: null });
  });
});
