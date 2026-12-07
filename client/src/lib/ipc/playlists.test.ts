import { beforeEach, describe, expect, it, vi } from 'vitest';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import { FRAG_EN, FRAG_ES, FRAG_PTB } from '../i18n/fragmentos/telas-b';
import { playlistDefinirCapa, playlistReorder } from './playlists';

describe('wrappers de playlists (lote B)', () => {
  beforeEach(() => {
    invoke.mockReset();
  });

  it('reordena pelo comando existente com a ordem nova', async () => {
    invoke.mockResolvedValue({ playlistId: 'pl1', etag: 'e2' });

    const saida = await playlistReorder('pl1', 'e1', [3, 1, 2]);

    expect(invoke).toHaveBeenCalledWith('playlist_reorder', {
      playlistId: 'pl1',
      etag: 'e1',
      trackIds: [3, 1, 2],
    });
    expect(saida.etag).toBe('e2');
  });

  it('define a capa com base64 e tipo de conteúdo', async () => {
    invoke.mockResolvedValue({ playlistId: 'pl1', etag: 'e2' });

    await playlistDefinirCapa('pl1', 'e1', 'aGVsbG8=', 'image/png');

    expect(invoke).toHaveBeenCalledWith('playlist_definir_capa', {
      playlistId: 'pl1',
      etag: 'e1',
      imageBase64: 'aGVsbG8=',
      contentType: 'image/png',
    });
  });

  it('define a capa sem tipo de conteúdo quando ausente', async () => {
    invoke.mockResolvedValue({ playlistId: 'pl1', etag: 'e2' });

    await playlistDefinirCapa('pl1', 'e1', 'aGVsbG8=');

    expect(invoke).toHaveBeenCalledWith('playlist_definir_capa', {
      playlistId: 'pl1',
      etag: 'e1',
      imageBase64: 'aGVsbG8=',
      contentType: null,
    });
  });
});

describe('fragmentos telas-b: capa e reordem', () => {
  it('traz PT/EN/ES para capa e reordem da playlist', () => {
    for (const chave of [
      'playlist.capa.titulo',
      'playlist.capa.escolher',
      'playlist.capa.salvar',
      'playlist.capa.cancelar',
      'playlist.capa.erro',
      'playlist.reordem.subir',
      'playlist.reordem.descer',
      'playlist.reordem.erro',
    ]) {
      expect(FRAG_PTB[chave], chave).toBeTruthy();
      expect(FRAG_EN[chave], chave).toBeTruthy();
      expect(FRAG_ES[chave], chave).toBeTruthy();
    }
    expect(FRAG_PTB['playlist.capa.titulo']).toBe('Trocar a capa');
  });
});
