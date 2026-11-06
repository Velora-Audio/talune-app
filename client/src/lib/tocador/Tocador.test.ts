import { describe, expect, it } from 'vitest';
import type { LibraryResults, QueueStatus, QueueView } from '../ipc/types';
import { Tocador, type DependenciasTocador } from './Tocador.svelte';

function status(parcial: Partial<QueueStatus> = {}): QueueStatus {
  return {
    trackId: '11',
    positionMs: 0,
    durationMs: 200_000,
    isPlaying: false,
    volume: 0.5,
    volumeForced: false,
    repeat: null,
    qualityLabel: null,
    qualityTier: null,
    sourceTitle: null,
    error: null,
    buffering: null,
    ...parcial,
  };
}

function fila(parcial: Partial<QueueView> = {}): QueueView {
  return {
    trackIds: ['11'],
    index: 0,
    shuffled: false,
    sourceTitle: null,
    ...parcial,
  };
}

function biblioteca(faixas: string[] = ['21', '22', '23']): LibraryResults {
  return {
    tracks: faixas.map((trackId) => ({
      trackId,
      title: `T${trackId}`,
      artistName: 'A',
      durationMs: 180_000,
    })),
  };
}

function bancada(agora = { ms: 1_000 }) {
  const enviados: number[] = [];
  const volumes: number[] = [];
  const chamadas: string[] = [];
  const filas: Array<{ faixas: string[]; indice: number }> = [];
  const timers: Array<{ em: number; acao: () => void }> = [];
  let ouvinte: ((status: QueueStatus) => void) | null = null;
  const deps: DependenciasTocador = {
    agoraMs: () => agora.ms,
    agendar: (atrasoMs, acao) => {
      const item = { em: agora.ms + atrasoMs, acao };
      timers.push(item);
      return () => {
        const indice = timers.indexOf(item);
        if (indice >= 0) timers.splice(indice, 1);
      };
    },
    status: () => Promise.resolve(status()),
    fila: () => Promise.resolve(fila()),
    play: () => {
      chamadas.push('play');
      return Promise.resolve(status({ isPlaying: true }));
    },
    pause: () => {
      chamadas.push('pause');
      return Promise.resolve(status({ isPlaying: false, positionMs: 1000 }));
    },
    next: () => {
      chamadas.push('next');
      return Promise.resolve(status({ trackId: '12' }));
    },
    previous: () => {
      chamadas.push('previous');
      return Promise.resolve(status({ trackId: '10' }));
    },
    seek: (seconds) => {
      enviados.push(seconds);
      return Promise.resolve(status({ positionMs: seconds * 1000 }));
    },
    volume: (nivel) => {
      volumes.push(nivel);
      return Promise.resolve(status({ volume: nivel }));
    },
    shuffle: () => {
      chamadas.push('shuffle');
      return Promise.resolve(status());
    },
    unshuffle: () => {
      chamadas.push('unshuffle');
      return Promise.resolve(status());
    },
    repeat: (mode) => {
      chamadas.push(`repeat:${mode}`);
      return Promise.resolve(status({ repeat: mode }));
    },
    biblioteca: () => Promise.resolve(biblioteca()),
    definirFila: (trackIds, index) => {
      filas.push({ faixas: [...trackIds], indice: index });
      return Promise.resolve(status({ trackId: trackIds[index] ?? '' }));
    },
    assinar: (handler) => {
      ouvinte = handler;
      return Promise.resolve(() => {
        ouvinte = null;
      });
    },
  };
  return {
    tocador: new Tocador(deps),
    enviados,
    volumes,
    chamadas,
    filas,
    timers,
    deps,
    emitir: (proximo: QueueStatus) => ouvinte?.(proximo),
  };
}

describe('Tocador', () => {
  it('atualizar mostra o id e não inventa título', async () => {
    const { tocador } = bancada();
    await tocador.atualizar();
    expect(tocador.faixaId).toBe('11');
    expect(tocador.foto).toBeNull();
    expect(tocador.volumeConhecido).toBe(true);
    expect(tocador.volume).toBe(0.5);
  });

  it('volume ausente deixa o controle desconhecido', async () => {
    const { tocador, deps } = bancada();
    deps.status = () => Promise.resolve(status({ volume: null, volumeForced: null }));
    await tocador.atualizar();
    expect(tocador.volumeConhecido).toBe(false);
    expect(tocador.volumeTravado).toBe(false);
  });

  it('anterior pede previous e não combina com seek', async () => {
    const { tocador, chamadas, enviados } = bancada();
    await tocador.atualizar();
    await tocador.anterior();
    expect(chamadas).toEqual(['previous']);
    expect(enviados).toEqual([]);
    expect(tocador.faixaId).toBe('10');
  });

  it('troca de faixa limpa o seek pendente', async () => {
    const { tocador, enviados } = bancada();
    await tocador.atualizar();
    tocador.pedirSeekVisual(0.5);
    expect(enviados).toEqual([100]);
    await tocador.proxima();
    expect(tocador.armazemSeek.pendente).toBeNull();
    expect(tocador.faixaId).toBe('12');
  });

  it('seek adiado envia o último no flush', async () => {
    const agora = { ms: 1_000 };
    const { tocador, enviados, timers } = bancada(agora);
    await tocador.atualizar();
    tocador.pedirSeekVisual(0.5);
    agora.ms = 1_050;
    tocador.pedirSeekVisual(0.8);
    expect(enviados).toEqual([100]);
    agora.ms = 1_200;
    timers[0]?.acao();
    expect(enviados).toEqual([100, 160]);
  });

  it('volume dentro da janela guarda pendente e o flush envia o último', async () => {
    const agora = { ms: 5_000 };
    const { tocador, volumes, timers } = bancada(agora);
    await tocador.atualizar();
    await tocador.definirVolume(0.2);
    agora.ms = 5_020;
    await tocador.definirVolume(0.7);
    expect(volumes).toEqual([0.2]);
    agora.ms = 5_075;
    timers.at(-1)?.acao();
    await Promise.resolve();
    expect(volumes).toEqual([0.2, 0.7]);
  });

  it('volume travado não envia', async () => {
    const { tocador, deps, volumes } = bancada();
    deps.status = () => Promise.resolve(status({ volumeForced: true }));
    await tocador.atualizar();
    await tocador.definirVolume(0.2);
    expect(tocador.volumeTravado).toBe(true);
    expect(volumes).toEqual([]);
  });

  it('erro de volume não vira erro geral', async () => {
    const { tocador, deps } = bancada();
    await tocador.atualizar();
    deps.volume = () => Promise.reject({ code: 'output', message: 'saída ocupada', retryable: true });
    await tocador.definirVolume(0.3);
    expect(tocador.erroVolume).toBe('saída ocupada');
    expect(tocador.erro).toBeNull();
  });

  it('evento de status acomoda seek e cleanup cancela o flush', async () => {
    const agora = { ms: 1_000 };
    const { tocador, timers, emitir } = bancada(agora);
    await tocador.atualizar();
    const parar = tocador.assinarEventos();
    await Promise.resolve();
    tocador.pedirSeekVisual(0.5);
    agora.ms = 1_050;
    tocador.pedirSeekVisual(0.25);
    expect(timers.length).toBe(1);
    emitir(status({ positionMs: 50_000 }));
    expect(tocador.armazemSeek.pendente).not.toBeNull();
    parar();
    expect(timers).toEqual([]);
  });

  it('embaralhado só fica verdadeiro quando a fila diz', async () => {
    const { tocador, deps } = bancada();
    deps.fila = () => Promise.resolve(fila({ shuffled: null }));
    await tocador.atualizar();
    expect(tocador.embaralhado).toBe(false);
    deps.fila = () => Promise.resolve(fila({ shuffled: true }));
    await tocador.alternarEmbaralhamento();
    expect(tocador.embaralhado).toBe(true);
  });

  it('tocar biblioteca embaralhada define a fila e toca', async () => {
    const { tocador, filas, chamadas } = bancada();
    await tocador.tocarBibliotecaEmbaralhada();
    expect(filas).toHaveLength(1);
    const pedido = filas[0] as { faixas: string[]; indice: number };
    expect([...pedido.faixas].sort()).toEqual(['21', '22', '23']);
    expect(pedido.indice).toBe(0);
    expect(chamadas).toContain('play');
    expect(tocador.ocupadoBiblioteca).toBe(false);
    expect(tocador.erro).toBeNull();
  });

  it('biblioteca vazia mostra erro sem chamar a fila', async () => {
    const { tocador, filas, chamadas, deps } = bancada();
    deps.biblioteca = () => Promise.resolve(biblioteca([]));
    await tocador.tocarBibliotecaEmbaralhada();
    expect(filas).toEqual([]);
    expect(chamadas).not.toContain('play');
    expect(tocador.erro).toBe('A biblioteca está vazia.');
    expect(tocador.ocupadoBiblioteca).toBe(false);
  });

  it('falha da biblioteca mostra erro e libera o botão', async () => {
    const { tocador, deps } = bancada();
    deps.biblioteca = () => Promise.reject(new Error('rede'));
    await tocador.tocarBibliotecaEmbaralhada();
    expect(tocador.erro).toBe('rede');
    expect(tocador.ocupadoBiblioteca).toBe(false);
  });

  it('repetição cicla desligado, todas, uma e volta', async () => {
    const { tocador, chamadas } = bancada();
    await tocador.atualizar();
    await tocador.alternarRepeticao();
    expect(chamadas).toEqual(['repeat:All']);
    expect(tocador.repeat).toBe('All');
    await tocador.alternarRepeticao();
    expect(tocador.repeat).toBe('One');
    await tocador.alternarRepeticao();
    expect(tocador.repeat).toBe('Off');
  });

  it('repetição sem faixa não chama o engine', async () => {
    const { tocador, chamadas, deps } = bancada();
    deps.status = () => Promise.resolve(status({ trackId: '' }));
    await tocador.atualizar();
    await tocador.alternarRepeticao();
    expect(chamadas).toEqual([]);
  });

  it('selo de qualidade vem do status, com tier quando o core manda', async () => {
    const { tocador, deps } = bancada();
    deps.status = () =>
      Promise.resolve(status({ qualityLabel: '24-BIT 96KHZ', qualityTier: 'hi_res' }));
    await tocador.atualizar();
    expect(tocador.qualidadeRotulo).toBe('24-BIT 96KHZ');
    expect(tocador.qualidadeTier).toBe('hi_res');
  });
});
