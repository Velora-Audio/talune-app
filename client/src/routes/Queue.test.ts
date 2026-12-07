import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import { FilaPainel, type ItemFila } from '../lib/fila/filaPainel.svelte';
import type { QueueStatus, QueueView, TrackRef } from '../lib/ipc/types';
import Queue from './Queue.svelte';

const fonte = readFileSync(new URL('./Queue.svelte', import.meta.url), 'utf8');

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
  index: 0,
  shuffled: false,
  source: null,
  sourceTitle: null,
  sourceKind: null,
  sourceItemType: null,
  sourceItemId: null,
};

function item(id: string, titulo: string): ItemFila {
  return {
    id,
    titulo,
    artista: 'Íris Cobalto',
    artistaId: '30',
    album: 'Maré de Vidro',
    albumId: '20',
    imagemId: null,
    images: null,
    duracaoMs: null,
  };
}

function filaCheia(): FilaPainel {
  const painel = new FilaPainel({
    fila: () => Promise.resolve(view),
    faixa: (id: string) => Promise.resolve({ trackId: id } as TrackRef),
    historico: () => Promise.resolve({ items: [], nextCursor: null }),
    tocarLista: () => Promise.resolve(status),
    tocarFaixa: () => Promise.resolve(status),
    definirFila: () => Promise.resolve(status),
    assinarFila: () => Promise.resolve(() => {}),
    assinarHistorico: () => Promise.resolve(() => {}),
  });
  painel.indice = 0;
  painel.itens = [item('11', 'Fio de Luz'), item('12', 'Neblina')];
  return painel;
}

describe('Queue', () => {
  it('página cheia lista as faixas com as ações ricas no cabeçalho', () => {
    const { body } = render(Queue, { props: { fila: filaCheia() } });

    expect(body).toContain('data-focus-key="route-queue"');
    expect(body).toContain('Fio de Luz');
    expect(body).toContain('Neblina');
    expect(body).toContain('Íris Cobalto');
    expect(body).toContain('Pular ocorrência');
    expect(body).toContain('Restaurar');
  });

  it('as futuras trazem o X de remover na linha', () => {
    const { body } = render(Queue, { props: { fila: filaCheia() } });

    expect(body).toMatch(/data-fila-remover="1"/);
    expect(body).not.toMatch(/data-fila-remover="0"/);
    expect(fonte).toContain('fila.remover(');
  });

  it('fila vazia explica em vez de inventar lista', () => {
    const fila = filaCheia();
    fila.itens = [];
    fila.indice = 0;

    const { body } = render(Queue, { props: { fila } });

    expect(body).toContain('Fila vazia');
    expect(body).not.toContain('<ol');
  });

  it('mesmas ações do painel: pular, restaurar e bloquear pelo core', () => {
    expect(fonte).toContain('queueSkipOccurrence()');
    expect(fonte).toContain('queueRestore()');
    expect(fonte).toContain('queueBlockArtist(');
    expect(fonte).toContain('queueUnblockArtist(');
    expect(fonte).toContain('comAcoesRicas(');
    expect(fonte).toContain('fila.carregar()');
    expect(fonte).toContain('fila.rica.erro');
  });
});
