import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const { tocador } = vi.hoisted(() => ({
  tocador: { faixaId: '', salvaFaixa: null as boolean | null },
}));

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));
vi.mock('@tauri-apps/api/event', () => ({ emit: vi.fn(), listen: vi.fn() }));
vi.mock('../../lib/tocador/Tocador.svelte', () => ({
  getTocador: () => tocador,
  setTocador: () => undefined,
}));

import { salvos } from '../../lib/salvos.svelte';
import BotaoSalvarFaixa from './BotaoSalvarFaixa.svelte';

const fonte = readFileSync(new URL('./BotaoSalvarFaixa.svelte', import.meta.url), 'utf8');

beforeEach(() => {
  tocador.faixaId = '';
  tocador.salvaFaixa = null;
  salvos.esquecer();
});

describe('BotaoSalvarFaixa', () => {
  it('sem faixa tocando fica desabilitado com o motivo', () => {
    const { body } = render(BotaoSalvarFaixa);

    expect(body).toContain('aria-label="Favoritar faixa"');
    expect(body).toContain('disabled');
    expect(body).toContain('title="Nada tocando"');
  });

  it('com faixa tocando e sem resposta do core, oferece favoritar', () => {
    tocador.faixaId = '77';

    const { body } = render(BotaoSalvarFaixa);

    expect(body).toContain('aria-label="Favoritar faixa"');
    expect(body).not.toContain('disabled');
    expect(body).not.toContain('aria-pressed="true"');
  });

  it('quando o core marcou a faixa como salva, mostra pressionado sem alternar', () => {
    tocador.faixaId = '77';
    tocador.salvaFaixa = true;

    const { body } = render(BotaoSalvarFaixa);

    expect(body).toContain('aria-label="Remover dos favoritos"');
    expect(body).toContain('aria-pressed="true"');
    expect(body).toContain('botao-acento');
  });

  it('quando o core respondeu salvo, mostra pressionado e oferece remover', async () => {
    tocador.faixaId = '77';
    const { invoke } = await import('@tauri-apps/api/core');
    vi.mocked(invoke).mockResolvedValueOnce({ kind: 'track', id: '77', saved: true });
    await salvos.alternar('track', '77', null);

    const { body } = render(BotaoSalvarFaixa);

    expect(body).toContain('aria-label="Remover dos favoritos"');
    expect(body).toContain('aria-pressed="true"');
    expect(body).toContain('botao-acento');
  });

  it('o clique envia a faixa atual como track, sem estado local paralelo', () => {
    expect(fonte).toContain("salvos.alternar('track', tocador.faixaId, base)");
    expect(fonte).toContain('foco="tocador-favorito"');
    expect(fonte).not.toContain('{@html}');
  });
});
