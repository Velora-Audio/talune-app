import { describe, expect, it } from 'vitest';
import type { LibraryResults, QueueScope, QueueSource, QueueStatus, QueueView, TrackRef } from '../ipc/types';
import { INTERVALO_ENVIO_VOLUME_MS } from './maquinaVolume';
import { PreferenciaVolume } from './preferenciaVolume.svelte';
import { Tocador, type DependenciasTocador } from './Tocador.svelte';

function status(parcial: Partial<QueueStatus> = {}): QueueStatus {
  return {
    trackId: '11',
    positionMs: 0,
    durationMs: 200_000,
    isPlaying: false,
    volume: 0.5,
    volumeForced: false,
    muted: false,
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
    ...parcial,
  };
}

function fila(parcial: Partial<QueueView> = {}): QueueView {
  return {
    trackIds: ['11'],
    index: 0,
    shuffled: false,
    source: null,
    sourceTitle: null,
    sourceKind: null,
    sourceItemType: null,
    sourceItemId: null,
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

function faixa(parcial: Partial<TrackRef> = {}): TrackRef {
  return {
    trackId: '11',
    title: 'Maré',
    artist: 'Vidro',
    album: 'Álbum',
    imageId: 'ab-cd',
    images: { url: 'https://images.example/{id}/{size}x{size}.jpg', sizes: [80, 160, 320] },
    ...parcial,
  };
}

async function esvaziar(): Promise<void> {
  for (let volta = 0; volta < 5; volta += 1) await Promise.resolve();
}

function armazemLocal(): Storage {
  const mapa = new Map<string, string>();
  return {
    get length() {
      return mapa.size;
    },
    clear: () => mapa.clear(),
    getItem: (chave: string) => mapa.get(chave) ?? null,
    key: (indice: number) => [...mapa.keys()][indice] ?? null,
    removeItem: (chave: string) => mapa.delete(chave),
    setItem: (chave: string, valor: string) => mapa.set(chave, valor),
  };
}

function bancada(agora = { ms: 1_000 }, preferencia = new PreferenciaVolume(() => armazemLocal())) {
  const enviados: number[] = [];
  const volumes: number[] = [];
  const mudos: boolean[] = [];
  const chamadas: string[] = [];
  const filas: Array<{ faixas: string[]; indice: number }> = [];
  const listas: Array<{ faixas: string[]; indice: number }> = [];
  const pedidosFaixa: string[] = [];
  const qualidades: string[] = [];
  const origens: Array<QueueSource | null> = [];
  const escopos: Array<QueueScope> = [];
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
    faixa: (trackId) => {
      pedidosFaixa.push(trackId);
      return Promise.resolve(faixa({ trackId, title: `Título ${trackId}` }));
    },
    qualidade: (quality) => {
      qualidades.push(quality);
      return Promise.resolve(status());
    },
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
    mute: (muted) => {
      mudos.push(muted);
      return Promise.resolve(status({ muted, volume: volumes.at(-1) ?? 0.5 }));
    },
    shuffle: () => {
      chamadas.push('shuffle');
      return Promise.resolve(status());
    },
    playShuffled: (trackIds, origem = null) => {
      chamadas.push('play-shuffled');
      filas.push({ faixas: trackIds, indice: 0 });
      origens.push(origem);
      return Promise.resolve(status({ isPlaying: true }));
    },
    playScope: (escopo) => {
      chamadas.push(`play-scope:${escopo.kind}`);
      escopos.push(escopo);
      return Promise.resolve(status({ isPlaying: true }));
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
    definirFila: (trackIds, index, origem = null) => {
      filas.push({ faixas: [...trackIds], indice: index });
      origens.push(origem);
      return Promise.resolve(status({ trackId: trackIds[index] ?? '' }));
    },
    tocarLista: (trackIds, index, origem = null) => {
      listas.push({ faixas: [...trackIds], indice: index });
      origens.push(origem);
      return Promise.resolve(status({ trackId: trackIds[index] ?? '', isPlaying: true }));
    },
    assinar: (handler) => {
      ouvinte = handler;
      return Promise.resolve(() => {
        ouvinte = null;
      });
    },
    preferencia,
  };
  return {
    tocador: new Tocador(deps),
    enviados,
    volumes,
    mudos,
    chamadas,
    filas,
    listas,
    pedidosFaixa,
    qualidades,
    origens,
    escopos,
    timers,
    deps,
    emitir: (proximo: QueueStatus) => ouvinte?.(proximo),
  };
}

describe('Tocador', () => {
  it('atualizar pede o metadado da faixa nova uma vez', async () => {
    const { tocador, pedidosFaixa, emitir } = bancada();
    await tocador.atualizar();
    expect(tocador.faixaId).toBe('11');
    expect(tocador.volumeConhecido).toBe(true);
    expect(tocador.volume).toBe(0.5);
    await esvaziar();
    expect(tocador.foto).toEqual({
      idFaixa: '11',
      titulo: 'Título 11',
      artista: 'Vidro',
      album: 'Álbum',
      artistaId: null,
      albumId: null,
      artistas: [],
      capa: 'talune-cover://localhost/image%2F160%2Fab%2Fcd',
      qualidades: [],
    });
    tocador.assinarEventos();
    await esvaziar();
    emitir(status({ positionMs: 4_000 }));
    await esvaziar();
    expect(pedidosFaixa).toEqual(['11']);
    expect(tocador.foto?.titulo).toBe('Título 11');
  });

  it('evento parcial de faixa nova hidrata a faixa e preserva o que não veio', async () => {
    const { tocador, deps, emitir } = bancada();
    const origem = { kind: 'album', title: 'Maré de Vidro', itemType: 'album', itemId: 'alb-7' };
    deps.status = () =>
      Promise.resolve(
        status({
          source: origem,
          qualityLabel: '16-BIT 44.1KHZ',
          qualityTier: 'lossless',
        }),
      );
    await tocador.atualizar();
    await esvaziar();
    tocador.assinarEventos();
    await esvaziar();

    emitir({
      trackId: '12',
      positionMs: 0,
      durationMs: 300_000,
      isPlaying: true,
      qualityLabel: '24-BIT 96KHZ',
      qualityTier: 'hi_res',
    } as QueueStatus);
    await esvaziar();

    expect(tocador.faixaId).toBe('12');
    expect(tocador.foto?.idFaixa).toBe('12');
    expect(tocador.foto?.titulo).toBe('Título 12');
    expect(tocador.foto?.capa).toBe('talune-cover://localhost/image%2F160%2Fab%2Fcd');
    expect(tocador.duracaoMs).toBe(300_000);
    expect(tocador.posicaoMs).toBe(0);
    expect(tocador.exibicaoMs).toBe(0);
    expect(tocador.fracao).toBe(0);
    expect(tocador.qualidadeRotulo).toBe('24-BIT 96KHZ');
    expect(tocador.qualidadeTier).toBe('hi_res');
    expect(tocador.volume).toBe(0.5);
    expect(tocador.volumeConhecido).toBe(true);
    expect(tocador.mudo).toBe(false);
    expect(tocador.repeat).toBeNull();
    expect(tocador.origem).toEqual(origem);
  });

  it('metadado atrasado de faixa antiga não sobrescreve a atual', async () => {
    const { tocador, deps } = bancada();
    const pendentes: Array<(ref: TrackRef) => void> = [];
    deps.faixa = () => new Promise((resolver) => pendentes.push(resolver));
    await tocador.atualizar();
    await tocador.proxima();
    expect(tocador.faixaId).toBe('12');
    pendentes[1]?.(faixa({ trackId: '12', title: 'Nova' }));
    await esvaziar();
    pendentes[0]?.(faixa({ trackId: '11', title: 'Velha' }));
    await esvaziar();
    expect(tocador.foto?.titulo).toBe('Nova');
  });

  it('sem faixa, a foto some e nada é pedido', async () => {
    const { tocador, deps, pedidosFaixa } = bancada();
    deps.status = () => Promise.resolve(status({ trackId: '' }));
    await tocador.atualizar();
    await esvaziar();
    expect(tocador.foto).toBeNull();
    expect(pedidosFaixa).toEqual([]);
  });

  it('falha do metadado deixa a foto vazia sem virar erro geral', async () => {
    const { tocador, deps } = bancada();
    deps.faixa = () => Promise.reject(new Error('rede'));
    await tocador.atualizar();
    await esvaziar();
    expect(tocador.foto).toBeNull();
    expect(tocador.erro).toBeNull();
  });

  it('mudo envia toggle e reflete status', async () => {
    const { tocador, mudos } = bancada();
    await tocador.atualizar();
    expect(tocador.mudo).toBe(false);
    await tocador.alternarMudo();
    expect(mudos).toEqual([true]);
    expect(tocador.mudo).toBe(true);
    await tocador.alternarMudo();
    expect(mudos).toEqual([true, false]);
    expect(tocador.mudo).toBe(false);
  });

  it('mudo funciona mesmo com volume travado', async () => {
    const { tocador, deps, mudos } = bancada();
    deps.status = () => Promise.resolve(status({ volumeForced: true, volumeLocked: true }));
    await tocador.atualizar();
    expect(tocador.volumeTravado).toBe(true);
    await tocador.alternarMudo();
    expect(mudos).toEqual([true]);
    expect(tocador.mudo).toBe(true);
  });

  it('qualidade envia o tier do wire e aplica o status', async () => {
    const { tocador, qualidades } = bancada();
    await tocador.atualizar();
    await tocador.definirQualidade('HI_RES_LOSSLESS');
    expect(qualidades).toEqual(['HI_RES_LOSSLESS']);
    expect(tocador.erroQualidade).toBeNull();
  });

  it('falha de qualidade vira erro próprio', async () => {
    const { tocador, deps } = bancada();
    deps.qualidade = () => Promise.reject({ code: 'x', message: 'qualidade recusada', retryable: false });
    await tocador.definirQualidade('LOW');
    expect(tocador.erroQualidade).toBe('qualidade recusada');
    expect(tocador.erro).toBeNull();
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

  it('rajada de volume envia uma vez por janela de 75 ms e o último valor vence', async () => {
    const agora = { ms: 5_000 };
    const { tocador, deps, timers } = bancada(agora);
    const envios: Array<{ nivel: number; em: number }> = [];
    deps.volume = (nivel) => {
      envios.push({ nivel, em: agora.ms });
      return Promise.resolve(status({ volume: nivel }));
    };
    await tocador.atualizar();
    await tocador.definirVolume(0.01);

    for (let passo = 1; passo <= 40; passo += 1) {
      agora.ms = 5_000 + passo * 5;
      await tocador.definirVolume(passo / 100);
      for (const timer of timers.filter((item) => item.em <= agora.ms)) timer.acao();
    }
    for (let ms = 5_205; ms <= 5_400; ms += 5) {
      agora.ms = ms;
      for (const timer of timers.filter((item) => item.em <= agora.ms)) timer.acao();
    }
    await Promise.resolve();

    expect(envios[0]).toEqual({ nivel: 0.01, em: 5_000 });
    for (const [indice, atual] of envios.entries()) {
      if (indice === 0) continue;
      const anterior = envios.at(indice - 1);
      if (!anterior) continue;
      expect(atual.em - anterior.em).toBeGreaterThanOrEqual(INTERVALO_ENVIO_VOLUME_MS);
    }
    expect(envios.length).toBeGreaterThanOrEqual(3);
    expect(envios.length).toBeLessThanOrEqual(6);
    expect(envios.at(-1)?.nivel).toBeCloseTo(0.4, 6);
  });

  it('soltar o trilho envia o pendente na hora, sem esperar a janela', async () => {
    const agora = { ms: 5_000 };
    const { tocador, volumes, timers } = bancada(agora);
    await tocador.atualizar();
    await tocador.definirVolume(0.2);
    agora.ms = 5_020;
    await tocador.definirVolume(0.7);
    expect(volumes).toEqual([0.2]);

    tocador.confirmarVolume();
    await Promise.resolve();

    expect(volumes).toEqual([0.2, 0.7]);
    expect(timers).toEqual([]);
    expect(tocador.volume).toBe(0.7);
  });

  it('confirmar sem pendente não envia nada', async () => {
    const { tocador, volumes } = bancada();
    await tocador.atualizar();
    await tocador.definirVolume(0.4);
    expect(volumes).toEqual([0.4]);

    tocador.confirmarVolume();
    await Promise.resolve();

    expect(volumes).toEqual([0.4]);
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

  it('tocar biblioteca embaralhada manda a ordem original e deixa o core embaralhar', async () => {
    const { tocador, filas, chamadas, deps } = bancada();
    deps.fila = () => Promise.resolve(fila({ shuffled: true }));
    await tocador.tocarBibliotecaEmbaralhada();
    expect(filas).toEqual([{ faixas: ['21', '22', '23'], indice: 0 }]);
    expect(chamadas).toEqual(['play-shuffled']);
    expect(tocador.embaralhado).toBe(true);
    expect(tocador.ocupadoBiblioteca).toBe(false);
    expect(tocador.erro).toBeNull();
  });

  it('tocar biblioteca manda a origem library e o core devolve a linha', async () => {
    const { tocador, deps, origens } = bancada();
    deps.playShuffled = (trackIds, origem = null) => {
      origens.push(origem);
      return Promise.resolve(status({ trackId: trackIds[0] ?? '', isPlaying: true, source: origem }));
    };
    await tocador.tocarBibliotecaEmbaralhada();
    expect(origens).toEqual([{ kind: 'library', title: 'Músicas' }]);
    expect(tocador.origem).toEqual({ kind: 'library', title: 'Músicas' });
  });

  it('origem tipada vem do status e some quando o core não manda', async () => {
    const { tocador, deps } = bancada();
    deps.status = () =>
      Promise.resolve(
        status({
          source: {
            kind: 'album',
            title: 'Maré de Vidro',
            itemType: 'album',
            itemId: 'alb-7',
          },
        }),
      );
    await tocador.atualizar();
    expect(tocador.origem).toEqual({
      kind: 'album',
      title: 'Maré de Vidro',
      itemType: 'album',
      itemId: 'alb-7',
    });
    deps.status = () => Promise.resolve(status({ source: null }));
    await tocador.atualizar();
    expect(tocador.origem).toBeNull();
  });

  it('tocar lista repassa a origem da coleção para o play', async () => {
    const { tocador, origens } = bancada();
    const origem = { kind: 'artist', title: 'Íris Cobalto', itemType: 'artist', itemId: 'art-3' };
    await tocador.tocarLista(['1', '2'], 1, origem);
    expect(origens).toEqual([origem]);
  });

  it('tocar embaralhado faz uma chamada play com shuffle e não monta fila nem pivô', async () => {
    const { tocador, filas, chamadas, deps } = bancada();
    deps.fila = () => Promise.resolve(fila({ shuffled: true }));
    const ok = await tocador.tocarEmbaralhado(['1', '', '2', '3']);
    expect(ok).toBe(true);
    expect(filas).toEqual([{ faixas: ['1', '2', '3'], indice: 0 }]);
    expect(chamadas).toEqual(['play-shuffled']);
    expect(tocador.embaralhado).toBe(true);
  });

  it('tocar artista embaralhado manda o escopo do core com o container', async () => {
    const { tocador, chamadas, escopos, deps } = bancada();
    deps.fila = () => Promise.resolve(fila({ shuffled: true }));
    const ok = await tocador.tocarArtistaEmbaralhado('1001');
    expect(ok).toBe(true);
    expect(chamadas).toEqual(['play-scope:artists']);
    expect(escopos).toEqual([{ kind: 'artists', container: 1001 }]);
    expect(tocador.embaralhado).toBe(true);
    expect(await tocador.tocarArtistaEmbaralhado('  ')).toBe(false);
    expect(chamadas).toEqual(['play-scope:artists']);
  });

  it('tocar artista embaralhado sem id numérico manda o escopo sem container', async () => {
    const { tocador, escopos } = bancada();
    expect(await tocador.tocarArtistaEmbaralhado('abc-1')).toBe(true);
    expect(escopos).toEqual([{ kind: 'artists' }]);
  });

  it('tocar artista embaralhado com erro do engine devolve false com erro', async () => {
    const { tocador, deps } = bancada();
    deps.playScope = () => Promise.reject(new Error('sem artista'));
    expect(await tocador.tocarArtistaEmbaralhado('1001')).toBe(false);
    expect(tocador.erro).toBe('sem artista');
  });

  it('tocar lista define a fila no índice e retoma sem trocar a fila por uma faixa', async () => {
    const { tocador, listas } = bancada();
    const ok = await tocador.tocarLista(['1', '2', '3'], 1);
    expect(ok).toBe(true);
    expect(listas).toEqual([{ faixas: ['1', '2', '3'], indice: 1 }]);
    expect(tocador.embaralhado).toBe(false);
  });

  it('lista vazia não chama o engine e falha devolve false com erro', async () => {
    const { tocador, filas, chamadas, deps } = bancada();
    expect(await tocador.tocarLista([], 0)).toBe(false);
    expect(await tocador.tocarEmbaralhado(['', ''])).toBe(false);
    expect(filas).toEqual([]);
    expect(chamadas).toEqual([]);
    deps.playShuffled = () => Promise.reject(new Error('sem fila'));
    expect(await tocador.tocarEmbaralhado(['1'])).toBe(false);
    expect(tocador.erro).toBe('sem fila');
  });

  it('alternar embaralhamento aplica o status do core e lê shuffled da fila', async () => {
    const { tocador, chamadas, deps } = bancada();
    await tocador.atualizar();
    deps.shuffle = () => {
      chamadas.push('shuffle');
      return Promise.resolve(status({ trackId: '11', isPlaying: true }));
    };
    deps.fila = () => Promise.resolve(fila({ shuffled: true }));
    await tocador.alternarEmbaralhamento();
    expect(chamadas).toEqual(['shuffle']);
    expect(tocador.tocando).toBe(true);
    expect(tocador.embaralhado).toBe(true);
    deps.fila = () => Promise.resolve(fila({ shuffled: false }));
    await tocador.alternarEmbaralhamento();
    expect(chamadas).toEqual(['shuffle', 'unshuffle']);
    expect(tocador.embaralhado).toBe(false);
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

  it('restaura volume e mudo da preferência uma vez quando o engine responde', async () => {
    const preferencia = new PreferenciaVolume(() => armazemLocal());
    preferencia.definir(0.35, true);
    const { tocador, volumes, mudos, emitir } = bancada({ ms: 1_000 }, preferencia);

    await tocador.atualizar();
    await esvaziar();

    expect(volumes).toEqual([0.35]);
    expect(mudos).toEqual([true]);
    expect(tocador.volume).toBe(0.35);
    expect(tocador.mudo).toBe(true);

    tocador.assinarEventos();
    await esvaziar();
    emitir(status({ positionMs: 2_000 }));
    await esvaziar();

    expect(volumes).toEqual([0.35]);
    expect(mudos).toEqual([true]);
  });

  it('evento parcial sem trava preserva a trava de volume conhecida', async () => {
    const { tocador, deps, emitir } = bancada();
    deps.status = () =>
      Promise.resolve(
        status({
          volume: 1,
          muted: false,
          volumeForced: true,
          volumeLocked: true,
          volumeLockReason: 'exclusive',
        }),
      );
    await tocador.atualizar();
    tocador.assinarEventos();
    await esvaziar();

    emitir({ trackId: '11', positionMs: 1_000, durationMs: 200_000, isPlaying: false } as QueueStatus);
    await esvaziar();

    expect(tocador.volumeTravado).toBe(true);
    expect(tocador.volumeLockReason).toBe('exclusive');
  });

  it('não reaplica a preferência de volume quando o volume está travado', async () => {
    const preferencia = new PreferenciaVolume(() => armazemLocal());
    preferencia.definir(0.3, false);
    const { tocador, deps, volumes } = bancada({ ms: 1_000 }, preferencia);
    deps.status = () =>
      Promise.resolve(status({ volume: 1, muted: false, volumeForced: true, volumeLocked: true }));

    await tocador.atualizar();
    await esvaziar();

    expect(tocador.volumeTravado).toBe(true);
    expect(volumes).toEqual([]);
  });

  it('guarda o volume e o mudo que o usuário confirmou', async () => {
    const preferencia = new PreferenciaVolume(() => armazemLocal());
    const { tocador } = bancada({ ms: 1_000 }, preferencia);
    await tocador.atualizar();
    await esvaziar();

    await tocador.definirVolume(0.2);
    expect(preferencia.nivel).toBe(0.2);
    await tocador.alternarMudo();
    expect(preferencia.mudo).toBe(true);
  });

  it('selo de qualidade vem do status, com tier quando o core manda', async () => {
    const { tocador, deps } = bancada();
    deps.status = () =>
      Promise.resolve(status({ qualityLabel: '24-BIT 96KHZ', qualityTier: 'hi_res' }));
    await tocador.atualizar();
    expect(tocador.qualidadeRotulo).toBe('24-BIT 96KHZ');
    expect(tocador.qualidadeTier).toBe('hi_res');
  });

  it('evento sem qualidade na mesma faixa preserva o último selo conhecido', async () => {
    const { tocador, deps, emitir } = bancada();
    deps.status = () =>
      Promise.resolve(status({ qualityLabel: '16-BIT 44.1KHZ', qualityTier: 'lossless' }));
    await tocador.atualizar();
    tocador.assinarEventos();
    await esvaziar();

    emitir(
      status({
        positionMs: 5_000,
        qualityLabel: null,
        qualityTier: null,
        qualityRequested: null,
      }),
    );
    await esvaziar();

    expect(tocador.faixaId).toBe('11');
    expect(tocador.qualidadeRotulo).toBe('16-BIT 44.1KHZ');
    expect(tocador.qualidadeTier).toBe('lossless');
  });

  it('faixa nova com saved marcado mostra o coração preenchido', async () => {
    const { tocador, deps, emitir } = bancada();
    deps.status = () => Promise.resolve(status({ saved: true }));
    await tocador.atualizar();
    expect(tocador.faixaId).toBe('11');
    expect(tocador.salvaFaixa).toBe(true);

    tocador.assinarEventos();
    await esvaziar();

    emitir(status({ trackId: '12', positionMs: 0, durationMs: 180_000, isPlaying: true }));
    await esvaziar();

    expect(tocador.faixaId).toBe('12');
    expect(tocador.salvaFaixa).toBeNull();
  });

  it('faixa nova sem qualidade não herda o selo da faixa anterior', async () => {
    const { tocador, deps, emitir } = bancada();
    deps.status = () =>
      Promise.resolve(status({ qualityLabel: '16-BIT 44.1KHZ', qualityTier: 'lossless' }));
    await tocador.atualizar();
    tocador.assinarEventos();
    await esvaziar();

    emitir({ trackId: '12', positionMs: 0, durationMs: 180_000, isPlaying: true } as QueueStatus);
    await esvaziar();

    expect(tocador.faixaId).toBe('12');
    expect(tocador.qualidadeRotulo).toBeNull();
    expect(tocador.qualidadeTier).toBeNull();
  });
});
