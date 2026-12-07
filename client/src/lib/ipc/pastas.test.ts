import { beforeEach, describe, expect, it, vi } from 'vitest';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import { FRAG_EN, FRAG_ES, FRAG_PTB } from '../i18n/fragmentos/telas-b';
import { pastasApagar, pastasCriar, pastasListar, pastasMover } from './pastas';

describe('wrappers de pastas', () => {
  beforeEach(() => {
    invoke.mockReset();
  });

  it('lista pastas sem params', async () => {
    invoke.mockResolvedValue({ folders: [] });

    await pastasListar();

    expect(invoke).toHaveBeenCalledWith('pastas_listar');
  });

  it('cria pasta só com o nome', async () => {
    invoke.mockResolvedValue({ folder: { id: 'p1', name: 'Treino', playlistIds: [] } });

    const saida = await pastasCriar('Treino');

    expect(invoke).toHaveBeenCalledWith('pastas_criar', { name: 'Treino' });
    expect(saida.folder.name).toBe('Treino');
  });

  it('apaga pasta pelo id', async () => {
    invoke.mockResolvedValue({ folderId: 'p1', deleted: true });

    await pastasApagar('p1');

    expect(invoke).toHaveBeenCalledWith('pastas_apagar', { folderId: 'p1' });
  });

  it('move playlist para a pasta', async () => {
    invoke.mockResolvedValue({ playlistId: 'pl1', folderId: 'p1' });

    await pastasMover('pl1', 'p1');

    expect(invoke).toHaveBeenCalledWith('pastas_mover', { playlistId: 'pl1', folderId: 'p1' });
  });

  it('tira playlist da pasta com folder nulo', async () => {
    invoke.mockResolvedValue({ playlistId: 'pl1', folderId: null });

    await pastasMover('pl1', null);

    expect(invoke).toHaveBeenCalledWith('pastas_mover', { playlistId: 'pl1', folderId: null });
  });
});

describe('fragmentos telas-b: pastas', () => {
  it('traz PT/EN/ES para a árvore de pastas', () => {
    for (const chave of [
      'pastas.titulo',
      'pastas.criar',
      'pastas.nome',
      'pastas.apagar',
      'pastas.mover-para',
      'pastas.sem-pasta',
      'pastas.vazia',
      'pastas.erro',
    ]) {
      expect(FRAG_PTB[chave], chave).toBeTruthy();
      expect(FRAG_EN[chave], chave).toBeTruthy();
      expect(FRAG_ES[chave], chave).toBeTruthy();
    }
    expect(FRAG_PTB['pastas.titulo']).toBe('Pastas');
  });
});
