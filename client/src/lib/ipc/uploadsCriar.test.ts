import { beforeEach, describe, expect, it, vi } from 'vitest';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import { FRAG_EN, FRAG_ES, FRAG_PTB } from '../i18n/fragmentos/telas-b';
import { uploadsCriarFaixa, uploadsCriarRelease } from './uploadsCriar';

describe('wrappers de criação de uploads', () => {
  beforeEach(() => {
    invoke.mockReset();
  });

  it('cria release com título e artista', async () => {
    invoke.mockResolvedValue({ id: 'r1' });

    const saida = await uploadsCriarRelease('EP Maré', 'art-1');

    expect(invoke).toHaveBeenCalledWith('uploads_criar_release', {
      title: 'EP Maré',
      artistId: 'art-1',
    });
    expect(saida.id).toBe('r1');
  });

  it('cria faixa com título, release e artista', async () => {
    invoke.mockResolvedValue({ id: 't1' });

    const saida = await uploadsCriarFaixa('Onda Um', 'r1', 'art-1');

    expect(invoke).toHaveBeenCalledWith('uploads_criar_faixa', {
      title: 'Onda Um',
      releaseId: 'r1',
      artistId: 'art-1',
    });
    expect(saida.id).toBe('t1');
  });
});

describe('fragmentos telas-b: uploads e dnd', () => {
  it('traz PT/EN/ES para criar uploads e arrastar', () => {
    for (const chave of [
      'uploads.criar.pilula',
      'uploads.criar.release.titulo',
      'uploads.criar.faixa.titulo',
      'uploads.criar.campo.titulo',
      'uploads.criar.campo.artista',
      'uploads.criar.campo.release',
      'uploads.criar.confirmar',
      'uploads.criar.cancelar',
      'uploads.criar.erro',
      'dnd.soltar-playlist',
      'dnd.soltar-pasta',
      'colecao.offline.chip',
      'colecao.offline.vazio',
      'sidebar.pins.fixar',
      'sidebar.pins.desafixar',
      'sidebar.pins.ordem',
      'sidebar.pins.subir',
      'sidebar.pins.descer',
    ]) {
      expect(FRAG_PTB[chave], chave).toBeTruthy();
      expect(FRAG_EN[chave], chave).toBeTruthy();
      expect(FRAG_ES[chave], chave).toBeTruthy();
    }
    expect(FRAG_PTB['uploads.criar.pilula']).toBe('+ Upload');
  });
});
