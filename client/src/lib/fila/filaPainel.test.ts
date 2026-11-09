import { afterEach, describe, expect, it, vi } from 'vitest';
import type { QueueStatus, QueueView, TrackRef } from '../ipc/types';
import {
  descricaoLimpeza,
  filaAbertaGravada,
  FilaPainel,
  gravarFilaAberta,
  rotuloContagem,
  rotuloOrigem,
  tituloDoItem,
  type DependenciasFila,
  type ItemFila,
} from './filaPainel.svelte';

function memoria(entradas: Record<string, string> = {}): Storage {
  const dados = new Map(Object.entries(entradas));
  return {
    getItem: (chave: string) => dados.get(chave) ?? null,
    setItem: (chave: string, valor: string) => {
      dados.set(chave, valor);
    },
    removeItem: (chave: string) => {
      dados.delete(chave);
    },
    clear: () => {
      dados.clear();
    },
    key: (indice: number) => [...dados.keys()][indice] ?? null,
    get length() {
      return dados.size;
    },
  };
}

afterEach(() => {
  vi.unstubAllGlobals();
});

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

function fila(trackIds: string[], index = 0): QueueView {
  return {
    trackIds,
    index,
    shuffled: false,
    source: null,
    sourceTitle: 'Maré de Vidro',
    sourceKind: 'album',
    sourceItemType: 'album',
    sourceItemId: '20',
  };
}

function referencia(id: string, titulo: string): TrackRef {
  return {
    trackId: id,
    title: titulo,
    artist: 'Íris Cobalto',
    album: 'Maré de Vidro',
    albumId: '20',
    imageId: 'alb/01',
    images: { url: 'https://images.example/{id}/{size}x{size}.jpg', sizes: [80, 160] },
    durationMs: 252_000,
  };
}

function dependencias(view = fila(['11', '12'], 1)): DependenciasFila & {
  fila: ReturnType<typeof vi.fn>;
  faixa: ReturnType<typeof vi.fn>;
  tocarLista: ReturnType<typeof vi.fn>;
  definirFila: ReturnType<typeof vi.fn>;
  assinarFila: ReturnType<typeof vi.fn>;
} {
  return {
    fila: vi.fn().mockResolvedValue(view),
    faixa: vi.fn((id: string) => Promise.resolve(referencia(id, `Faixa ${id}`))),
    tocarLista: vi.fn().mockResolvedValue(status),
    definirFila: vi.fn().mockResolvedValue(status),
    assinarFila: vi.fn().mockResolvedValue(() => {}),
  };
}

describe('FilaPainel', () => {
  it('abre carregando a fila, o índice e a origem', async () => {
    const deps = dependencias();
    const painel = new FilaPainel(deps);

    await painel.abrir();

    expect(painel.aberta).toBe(true);
    expect(painel.indice).toBe(1);
    expect(painel.itens.map((item) => item.id)).toEqual(['11', '12']);
    expect(painel.itens[0]?.titulo).toBe('Faixa 11');
    expect(painel.origem?.kind).toBe('album');
    expect(rotuloOrigem(painel.origem)).toBe('Álbum · Maré de Vidro');
  });

  it('grava aberto e fechado como preferência local de layout', async () => {
    const armazem = memoria();
    vi.stubGlobal('localStorage', armazem);
    const painel = new FilaPainel(dependencias());

    await painel.abrir();
    expect(armazem.getItem('talune.fila-aberta')).toBe('true');

    painel.fechar();
    expect(armazem.getItem('talune.fila-aberta')).toBe('false');
  });

  it('restaura a preferência aberta e carrega a fila ao iniciar', async () => {
    vi.stubGlobal('localStorage', memoria({ 'talune.fila-aberta': 'true' }));
    const deps = dependencias();
    const painel = new FilaPainel(deps);

    expect(painel.aberta).toBe(true);
    await painel.iniciar();

    expect(deps.fila).toHaveBeenCalledTimes(1);
    expect(painel.itens.map((item) => item.id)).toEqual(['11', '12']);
  });

  it('não carrega ao iniciar quando a preferência é fechada', async () => {
    vi.stubGlobal('localStorage', memoria());
    const deps = dependencias();
    const painel = new FilaPainel(deps);

    await painel.iniciar();

    expect(painel.aberta).toBe(false);
    expect(deps.fila).not.toHaveBeenCalled();
  });

  it('reaproveita metadado já buscado ao recarregar', async () => {
    const deps = dependencias();
    const painel = new FilaPainel(deps);

    await painel.abrir();
    await painel.carregar();

    expect(deps.faixa).toHaveBeenCalledTimes(2);
    expect(deps.fila).toHaveBeenCalledTimes(2);
  });

  it('pula para a faixa clicada reenviando a ordem atual', async () => {
    const deps = dependencias();
    const painel = new FilaPainel(deps);
    await painel.abrir();

    await painel.tocar(1);

    expect(deps.tocarLista).toHaveBeenCalledWith(['11', '12'], 1);
    expect(deps.fila).toHaveBeenCalledTimes(2);
  });

  it('limpa a fila com lista vazia, só depois de confirmar', async () => {
    const deps = dependencias();
    const painel = new FilaPainel(deps);
    await painel.abrir();

    painel.pedirLimpeza();
    expect(painel.confirmandoLimpeza).toBe(true);
    expect(deps.definirFila).not.toHaveBeenCalled();

    await painel.limpar();

    expect(deps.definirFila).toHaveBeenCalledWith([], 0);
    expect(painel.confirmandoLimpeza).toBe(false);
  });

  it('não abre confirmação com a fila vazia', async () => {
    const deps = dependencias(fila([], 0));
    const painel = new FilaPainel(deps);
    await painel.abrir();

    painel.pedirLimpeza();

    expect(painel.confirmandoLimpeza).toBe(false);
  });

  it('mostra erro quando a fila não carrega e mantém o painel aberto', async () => {
    const deps = dependencias();
    deps.fila.mockRejectedValueOnce(new Error('engine fora'));
    const painel = new FilaPainel(deps);

    await painel.abrir();

    expect(painel.erro).toBe('engine fora');
    expect(painel.itens).toEqual([]);
    expect(painel.aberta).toBe(true);
  });

  it('escuta queue.changed enquanto aberto e para ao fechar', async () => {
    const deps = dependencias();
    let aoMudar: (() => void) | null = null;
    const parar = vi.fn();
    deps.assinarFila.mockImplementation((handler: () => void) => {
      aoMudar = handler;
      return Promise.resolve(parar);
    });
    const painel = new FilaPainel(deps);

    await painel.abrir();
    expect(aoMudar).not.toBeNull();
    (aoMudar as (() => void) | null)?.();
    await Promise.resolve();
    expect(deps.fila).toHaveBeenCalledTimes(2);

    painel.fechar();
    expect(parar).toHaveBeenCalledTimes(1);
  });

  it('fechar descarta resposta atrasada da fila', async () => {
    const deps = dependencias();
    const painel = new FilaPainel(deps);
    await painel.abrir();
    let liberar: ((view: QueueView) => void) | null = null;
    deps.fila.mockImplementationOnce(
      () => new Promise<QueueView>((resolve) => (liberar = resolve)),
    );

    const promessa = painel.carregar();
    painel.fechar();
    (liberar as ((view: QueueView) => void) | null)?.(fila(['99'], 0));
    await promessa;

    expect(painel.itens).toEqual([]);
    expect(painel.aberta).toBe(false);
  });
});

describe('preferência de abertura', () => {
  it('lê e grava a chave local de layout', () => {
    const armazem = memoria();
    vi.stubGlobal('localStorage', armazem);

    expect(filaAbertaGravada()).toBe(false);
    gravarFilaAberta(true);
    expect(armazem.getItem('talune.fila-aberta')).toBe('true');
    expect(filaAbertaGravada()).toBe(true);
    gravarFilaAberta(false);
    expect(filaAbertaGravada()).toBe(false);
  });
});

describe('rótulos da fila', () => {
  it('conta faixas no singular e no plural', () => {
    expect(rotuloContagem(0)).toBe('0 faixas');
    expect(rotuloContagem(1)).toBe('1 faixa');
    expect(rotuloContagem(12)).toBe('12 faixas');
  });

  it('descreve a consequência de limpar com a contagem certa', () => {
    expect(descricaoLimpeza(1)).toBe('Isto remove 1 faixa da fila. A reprodução para.');
    expect(descricaoLimpeza(12)).toBe('Isto remove 12 faixas da fila. A reprodução para.');
  });

  it('compõe a origem por tipo e título, sem inventar campo', () => {
    expect(
      rotuloOrigem({ kind: 'playlist', titulo: 'Foco', itemType: 'playlist', itemId: '1' }),
    ).toBe('Playlist · Foco');
    expect(
      rotuloOrigem({ kind: null, titulo: 'Foco', itemType: null, itemId: '1' }),
    ).toBe('Foco');
    expect(rotuloOrigem({ kind: null, titulo: null, itemType: null, itemId: null })).toBeNull();
  });

  it('cai no id da faixa quando o metadado não veio', () => {
    const item: ItemFila = {
      id: '77',
      titulo: null,
      artista: null,
      album: null,
      albumId: null,
      imagemId: null,
      images: null,
      duracaoMs: null,
    };
    expect(tituloDoItem(item)).toBe('Faixa 77');
  });
});
