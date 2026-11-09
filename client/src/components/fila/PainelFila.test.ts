import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import PainelFila from './PainelFila.svelte';
import { FilaPainel, type ItemFila } from '../../lib/fila/filaPainel.svelte';
import type { QueueStatus, QueueView, TrackRef } from '../../lib/ipc/types';

const aqui = dirname(fileURLToPath(import.meta.url));

function fonte(): string {
  return readFileSync(join(aqui, 'PainelFila.svelte'), 'utf8');
}

const status: QueueStatus = {
  trackId: '',
  positionMs: 0,
  durationMs: 0,
  isPlaying: false,
  volume: null,
  volumeForced: null,
  muted: null,
  qualityRequested: null,
  volumeLocked: null,
  volumeLockReason: null,
  repeat: null,
  qualityLabel: null,
  qualityTier: null,
  mode: null,
  deviceId: null,
  fallback: null,
  source: null,
  error: null,
  buffering: null,
};

const view: QueueView = {
  trackIds: ['11', '12'],
  index: 1,
  shuffled: false,
  source: null,
  sourceTitle: 'Maré de Vidro',
  sourceKind: 'album',
  sourceItemType: 'album',
  sourceItemId: '20',
};

const itens: ItemFila[] = [
  {
    id: '11',
    titulo: 'Fio de Luz',
    artista: 'Íris Cobalto',
    album: 'Maré de Vidro',
    albumId: '20',
    imagemId: 'alb/01',
    images: null,
    duracaoMs: 252_000,
  },
  {
    id: '12',
    titulo: 'Neblina',
    artista: 'Íris Cobalto',
    album: 'Maré de Vidro',
    albumId: '20',
    imagemId: 'alb/01',
    images: null,
    duracaoMs: 266_000,
  },
];

function painelAberto(): FilaPainel {
  const painel = new FilaPainel({
    fila: () => Promise.resolve(view),
    faixa: (id: string) =>
      Promise.resolve({ trackId: id } as TrackRef),
    tocarLista: () => Promise.resolve(status),
    definirFila: () => Promise.resolve(status),
    assinarFila: () => Promise.resolve(() => {}),
  });
  painel.aberta = true;
  painel.indice = 1;
  painel.itens = itens;
  painel.origem = {
    kind: 'album',
    titulo: 'Maré de Vidro',
    itemType: 'album',
    itemId: '20',
  };
  return painel;
}

describe('PainelFila', () => {
  it('abre como aside ancorado, sem diálogo modal, com cabeçalho, contagem e origem', () => {
    const { body } = render(PainelFila, { props: { fila: painelAberto() } });

    expect(body).toMatch(/<aside[^>]*aria-label="Fila de reprodução"/);
    expect(body).not.toContain('role="dialog"');
    expect(body).not.toContain('aria-modal');
    expect(body).toContain('Fila');
    expect(body).toContain('2 faixas');
    expect(body).toContain('Tocando de');
    expect(body).toContain('Álbum · Maré de Vidro');
  });

  it('lista capa, título, artista, duração e link do álbum com a faixa', () => {
    const { body } = render(PainelFila, { props: { fila: painelAberto() } });

    expect(body).toContain('Fio de Luz');
    expect(body).toContain('Neblina');
    expect(body).toContain('4:12');
    expect(body).toContain('4:26');
    expect(body).toContain('#/detail/20?tipo=album&amp;faixa=11');
    expect(body).toContain('Abrir álbum de Fio de Luz');
  });

  it('marca só a posição atual e anuncia a faixa atual', () => {
    const { body } = render(PainelFila, { props: { fila: painelAberto() } });

    expect(body.match(/aria-current="true"/g)).toHaveLength(1);
    expect(body).toContain('Tocando agora: Neblina');
    expect(body).toContain('aria-live="polite"');
  });

  it('mostra Limpar fila com a lista e esconde Salvar como playlist', () => {
    const { body } = render(PainelFila, { props: { fila: painelAberto() } });

    expect(body).toContain('Limpar fila');
    expect(body).not.toContain('Salvar como playlist');
  });

  it('fila vazia não mostra Limpar fila nem lista inventada', () => {
    const painel = painelAberto();
    painel.itens = [];
    painel.indice = 0;
    painel.origem = null;

    const { body } = render(PainelFila, { props: { fila: painel } });

    expect(body).toContain('Fila vazia');
    expect(body).not.toContain('Limpar fila');
    expect(body).not.toContain('<ol');
    expect(body).not.toContain('Tocando de');
  });

  it('confirmação explica a consequência, com cancelar e perigo', () => {
    const painel = painelAberto();
    painel.confirmandoLimpeza = true;

    const { body } = render(PainelFila, { props: { fila: painel } });

    expect(body).toContain('Limpar fila?');
    expect(body).toContain('Isto remove 2 faixas da fila. A reprodução para.');
    expect(body).toContain('A fila fica vazia e a reprodução para.');
    expect(body).toContain('Cancelar');
    expect(body).toContain('data-variante="perigo"');
    expect(body).toMatch(/<button[^>]*autofocus/);
  });

  it('fechado não desenha o painel', () => {
    const painel = painelAberto();
    painel.aberta = false;

    const { body } = render(PainelFila, { props: { fila: painel } });

    expect(body).not.toContain('<aside');
    expect(body).not.toContain('Limpar fila');
  });

  it('tripwire: sem html cru, sem modal e sem foco preso', () => {
    const origem = fonte();

    expect(origem).not.toContain('{@html}');
    expect(origem).not.toContain('Salvar como playlist');
    expect(origem).not.toContain('role="dialog"');
    expect(origem).not.toContain('aria-modal');
    expect(origem).not.toContain('onpointerdown');
    expect(origem).not.toContain('prenderFoco');
    expect(origem).toContain("from '../../lib/fila/filaPainelInstancia'");
    expect(origem).toContain('deveAlternarFila');
    expect(origem).toContain('focoDentroDoPainel');
    expect(origem).toContain('aria-label="Fila de reprodução"');
    expect(origem).toContain('var(--tl-size-queue-panel)');
    expect(origem).toContain('grid-column: 3');
    expect(origem).toContain('prefers-reduced-motion: no-preference');
  });
});
