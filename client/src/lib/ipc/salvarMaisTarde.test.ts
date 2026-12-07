import { beforeEach, describe, expect, it, vi } from 'vitest';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import { FRAG_EN, FRAG_ES, FRAG_PTB } from '../i18n/fragmentos/telas-b';
import { salvarMaisTardeDefinir, salvarMaisTardeListar } from './salvarMaisTarde';

describe('wrappers de salvar para depois', () => {
  beforeEach(() => {
    invoke.mockReset();
  });

  it('lista sem cursor na primeira página', async () => {
    invoke.mockResolvedValue({ items: [], next: null });

    await salvarMaisTardeListar();

    expect(invoke).toHaveBeenCalledWith('salvar_mais_tarde_listar', { cursor: null });
  });

  it('lista com cursor na continuação', async () => {
    invoke.mockResolvedValue({ items: [], next: null });

    await salvarMaisTardeListar('cur-1');

    expect(invoke).toHaveBeenCalledWith('salvar_mais_tarde_listar', { cursor: 'cur-1' });
  });

  it('marca item para depois com kind do contrato', async () => {
    invoke.mockResolvedValue(null);

    await salvarMaisTardeDefinir('tracks', 't1', true);

    expect(invoke).toHaveBeenCalledWith('salvar_mais_tarde_definir', {
      kind: 'tracks',
      id: 't1',
      salvar: true,
    });
  });

  it('desmarca item para depois', async () => {
    invoke.mockResolvedValue(null);

    await salvarMaisTardeDefinir('albums', 'a1', false);

    expect(invoke).toHaveBeenCalledWith('salvar_mais_tarde_definir', {
      kind: 'albums',
      id: 'a1',
      salvar: false,
    });
  });
});

describe('fragmentos telas-b: salvar', () => {
  it('traz PT/EN/ES para a seção salvar', () => {
    for (const chave of [
      'salvar.aba.todas',
      'salvar.aba.albuns',
      'salvar.aba.faixas',
      'salvar.aba.artistas',
      'salvar.aba.playlists',
      'salvar.aba.videos',
      'salvar.vazio.titulo',
      'salvar.vazio.corpo',
      'salvar.menu.adicionar',
      'salvar.menu.remover',
      'salvar.erro',
    ]) {
      expect(FRAG_PTB[chave], chave).toBeTruthy();
      expect(FRAG_EN[chave], chave).toBeTruthy();
      expect(FRAG_ES[chave], chave).toBeTruthy();
    }
    expect(FRAG_PTB['salvar.menu.adicionar']).toBe('Salvar para mais tarde');
  });
});
