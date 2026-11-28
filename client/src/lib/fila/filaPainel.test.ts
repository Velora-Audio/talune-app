import { afterEach, describe, expect, it, vi } from 'vitest';
import { MOLDE_DE_CAPA_LOCAL } from '../ipc/capas';
import type {
  LibraryHistoryEntry,
  LibraryHistoryPage,
  QueueSource,
  QueueStatus,
  QueueView,
  TrackRef,
} from '../ipc/types';
import {
  descricaoLimpeza,
  filaAbertaGravada,
  FilaPainel,
  gravarFilaAberta,
  rotuloContagem,
  rotuloMovimento,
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

const origemDoAlbum: QueueSource = {
  kind: 'album',
  title: 'Maré de Vidro',
  itemType: 'album',
  itemId: '20',
};

function fila(trackIds: string[], index = 0, source: QueueSource | null = null): QueueView {
  return {
    trackIds,
    index,
    shuffled: false,
    source,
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
    artistId: '30',
    albumId: '20',
    imageId: 'alb/01',
    images: { url: 'https://images.example/{id}/{size}x{size}.jpg', sizes: [80, 160] },
    durationMs: 252_000,
  };
}

function execucao(playId: number, trackId: string): LibraryHistoryEntry {
  return {
    playId,
    trackId,
    title: `Faixa ${trackId}`,
    artist: 'Íris Cobalto',
    album: 'Maré de Vidro',
    albumId: '20',
    imageId: 'alb/01',
    durationMs: 252_000,
    playedAt: 1_760_000_000_000 + playId,
  };
}

function paginaHistorico(
  items: LibraryHistoryEntry[] = [],
  nextCursor: string | null = null,
): LibraryHistoryPage {
  return { items, nextCursor };
}

function dependencias(view = fila(['11', '12'], 1)): DependenciasFila & {
  fila: ReturnType<typeof vi.fn>;
  faixa: ReturnType<typeof vi.fn>;
  historico: ReturnType<typeof vi.fn>;
  tocarLista: ReturnType<typeof vi.fn>;
  tocarFaixa: ReturnType<typeof vi.fn>;
  definirFila: ReturnType<typeof vi.fn>;
  assinarFila: ReturnType<typeof vi.fn>;
  assinarHistorico: ReturnType<typeof vi.fn>;
} {
  return {
    fila: vi.fn().mockResolvedValue(view),
    faixa: vi.fn((id: string) => Promise.resolve(referencia(id, `Faixa ${id}`))),
    historico: vi.fn().mockResolvedValue(paginaHistorico()),
    tocarLista: vi.fn().mockResolvedValue(status),
    tocarFaixa: vi.fn().mockResolvedValue(status),
    definirFila: vi.fn().mockResolvedValue(status),
    assinarFila: vi.fn().mockResolvedValue(() => {}),
    assinarHistorico: vi.fn().mockResolvedValue(() => {}),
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

  it('depois de limpar, fecha o painel direto, grava fechado e não recarrega a fila', async () => {
    const armazem = memoria({ 'talune.fila-aberta': 'true' });
    vi.stubGlobal('localStorage', armazem);
    const deps = dependencias();
    const parar = vi.fn();
    deps.assinarFila.mockResolvedValue(parar);
    const painel = new FilaPainel(deps);
    await painel.abrir();
    await painel.iniciar();
    painel.pedirLimpeza();

    await painel.limpar();

    expect(painel.aberta).toBe(false);
    expect(painel.confirmandoLimpeza).toBe(false);
    expect(armazem.getItem('talune.fila-aberta')).toBe('false');
    expect(painel.itens).toEqual([]);
    expect(deps.fila).toHaveBeenCalledTimes(1);
    expect(parar).toHaveBeenCalledTimes(1);
    expect(painel.ocupada).toBe(false);
  });

  it('se limpar falhar, mantém o painel aberto com o erro', async () => {
    const deps = dependencias();
    deps.definirFila.mockRejectedValueOnce(new Error('engine fora'));
    const painel = new FilaPainel(deps);
    await painel.abrir();
    painel.pedirLimpeza();

    await painel.limpar();

    expect(painel.aberta).toBe(true);
    expect(painel.erro).toBe('engine fora');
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

describe('seções da fila', () => {
  it('mostra o histórico do core da mais antiga para a mais recente, sem usar o snapshot', async () => {
    const deps = dependencias(fila(['11', '12', '13', '14'], 2));
    deps.historico.mockResolvedValue(
      paginaHistorico([execucao(3, '30'), execucao(2, '20'), execucao(1, '10')]),
    );
    const painel = new FilaPainel(deps);

    await painel.abrir();

    expect(painel.historico.map((entrada) => entrada.item.id)).toEqual(['10', '20', '30']);
    expect(painel.historico.map((entrada) => entrada.chave)).toEqual([
      'execucao:1',
      'execucao:2',
      'execucao:3',
    ]);
    expect(painel.atual?.item.id).toBe('13');
    expect(painel.proximas.map((entrada) => entrada.item.id)).toEqual(['14']);
    expect(painel.proximas.map((entrada) => entrada.indice)).toEqual([3]);
  });

  it('usa o molde local de capa nas execuções do histórico', async () => {
    const deps = dependencias(fila(['11', '12'], 0));
    deps.historico.mockResolvedValue(paginaHistorico([execucao(1, '10')]));
    const painel = new FilaPainel(deps);

    await painel.abrir();

    expect(painel.historico[0]?.item.imagemId).toBe('alb/01');
    expect(painel.historico[0]?.item.images).toBe(MOLDE_DE_CAPA_LOCAL);
  });

  it('com a primeira faixa tocando e sem execuções, não há histórico', async () => {
    const painel = new FilaPainel(dependencias(fila(['11', '12'], 0)));

    await painel.abrir();

    expect(painel.historico).toEqual([]);
    expect(painel.atual?.item.id).toBe('11');
    expect(painel.proximas.map((entrada) => entrada.item.id)).toEqual(['12']);
  });

  it('fila vazia não tem faixa atual', async () => {
    const painel = new FilaPainel(dependencias(fila([], 0)));

    await painel.abrir();

    expect(painel.atual).toBeNull();
    expect(painel.historico).toEqual([]);
    expect(painel.proximas).toEqual([]);
  });

  it('dá chave estável por id e ocorrência, mesmo com faixa repetida', async () => {
    const painel = new FilaPainel(dependencias(fila(['11', '12', '11'], 0)));

    await painel.abrir();

    const chaves = [painel.atual, ...painel.proximas].map((entrada) => entrada?.chave);
    expect(chaves).toEqual(['11#0', '12#0', '11#1']);
  });

  it('carrega execuções mais antigas pelo cursor e preserva a ordem de exibição', async () => {
    const deps = dependencias();
    deps.historico
      .mockResolvedValueOnce(paginaHistorico([execucao(3, '30'), execucao(2, '20')], 'opaco:2'))
      .mockResolvedValueOnce(paginaHistorico([execucao(1, '10')]));
    const painel = new FilaPainel(deps);
    await painel.abrir();

    expect(painel.historicoTemMais).toBe(true);
    expect(await painel.carregarMaisHistorico()).toBe(true);

    expect(deps.historico).toHaveBeenNthCalledWith(2, { limit: 50, cursor: 'opaco:2' });
    expect(painel.historico.map((entrada) => entrada.item.id)).toEqual(['10', '20', '30']);
    expect(painel.historicoTemMais).toBe(false);
    expect(await painel.carregarMaisHistorico()).toBe(false);
  });

  it('recarrega só o histórico no evento e para de assinar ao fechar', async () => {
    const deps = dependencias();
    let aoMudar: (() => void) | null = null;
    const parar = vi.fn();
    deps.assinarHistorico.mockImplementation((handler: () => void) => {
      aoMudar = handler;
      return Promise.resolve(parar);
    });
    const painel = new FilaPainel(deps);
    await painel.abrir();
    deps.fila.mockClear();
    deps.historico.mockResolvedValue(paginaHistorico([execucao(4, '40')]));

    (aoMudar as (() => void) | null)?.();
    await Promise.resolve();
    await Promise.resolve();

    expect(deps.fila).not.toHaveBeenCalled();
    expect(deps.historico).toHaveBeenCalledTimes(2);
    expect(painel.historico.map((entrada) => entrada.item.id)).toEqual(['40']);
    painel.fechar();
    expect(parar).toHaveBeenCalledTimes(1);
    expect(painel.historico).toEqual([]);
  });

  it('toca uma execução pela faixa e não pelo índice da fila', async () => {
    const deps = dependencias();
    deps.historico.mockResolvedValue(paginaHistorico([execucao(8, '99')]));
    const painel = new FilaPainel(deps);
    await painel.abrir();

    await painel.tocarHistorico(8);

    expect(deps.tocarFaixa).toHaveBeenCalledWith('99');
    expect(deps.tocarLista).not.toHaveBeenCalled();
    expect(deps.fila).toHaveBeenCalledTimes(2);
  });

  it('projeta o id do artista para a ação de ir ao artista', async () => {
    const painel = new FilaPainel(dependencias());

    await painel.abrir();

    expect(painel.itens[0]?.artistaId).toBe('30');
  });

  it('pede o posicionamento ao abrir e libera quando a tela confirma', async () => {
    const painel = new FilaPainel(dependencias());
    expect(painel.aguardandoPosicionamento).toBe(false);

    await painel.abrir();
    expect(painel.aguardandoPosicionamento).toBe(true);

    painel.confirmarPosicionamento();
    expect(painel.aguardandoPosicionamento).toBe(false);
  });

  it('pede o posicionamento também ao iniciar com a preferência aberta, e não ao recarregar', async () => {
    vi.stubGlobal('localStorage', memoria({ 'talune.fila-aberta': 'true' }));
    const painel = new FilaPainel(dependencias());

    await painel.iniciar();
    expect(painel.aguardandoPosicionamento).toBe(true);
    painel.confirmarPosicionamento();

    await painel.carregar();
    expect(painel.aguardandoPosicionamento).toBe(false);
  });

  it('fechar cancela o posicionamento pendente', async () => {
    const painel = new FilaPainel(dependencias());
    await painel.abrir();

    painel.fechar();

    expect(painel.aguardandoPosicionamento).toBe(false);
  });
});

describe('reordenar e remover', () => {
  function ordenada(): ReturnType<typeof dependencias> {
    return dependencias(fila(['11', '12', '13', '14', '15'], 1, origemDoAlbum));
  }

  it('move uma próxima enviando a fila inteira, o índice atual e a origem', async () => {
    const deps = ordenada();
    const painel = new FilaPainel(deps);
    await painel.abrir();

    const enviou = await painel.mover(3, 2);

    expect(enviou).toBe(true);
    expect(deps.definirFila).toHaveBeenCalledWith(
      ['11', '12', '14', '13', '15'],
      1,
      origemDoAlbum,
    );
    expect(deps.fila).toHaveBeenCalledTimes(2);
    expect(painel.ocupada).toBe(false);
  });

  it('depois de mover, a verdade é a que o core devolve, não a ordem pedida', async () => {
    const deps = ordenada();
    const painel = new FilaPainel(deps);
    await painel.abrir();
    deps.fila.mockResolvedValueOnce(fila(['11', '12', '15', '14', '13'], 1, origemDoAlbum));

    await painel.mover(3, 2);

    expect(painel.itens.map((item) => item.id)).toEqual(['11', '12', '15', '14', '13']);
  });

  it('anuncia o movimento para leitor de tela depois que o core responde', async () => {
    const painel = new FilaPainel(ordenada());
    await painel.abrir();

    await painel.mover(3, 2);

    expect(painel.aviso).toBe('Faixa 14 movida para a posição 1 de 3 em A seguir');
  });

  it('não envia nada ao mover a faixa atual, o histórico ou para cima da atual', async () => {
    const deps = ordenada();
    const painel = new FilaPainel(deps);
    await painel.abrir();

    const resultados = [
      await painel.mover(1, 2),
      await painel.mover(0, 3),
      await painel.mover(2, 1),
      await painel.mover(3, 3),
      await painel.mover(3, 9),
    ];

    expect(resultados).toEqual([false, false, false, false, false]);
    expect(deps.definirFila).not.toHaveBeenCalled();
    expect(painel.aviso).toBe('');
  });

  it('ignora um segundo movimento enquanto o primeiro está em curso', async () => {
    const deps = ordenada();
    let liberar: (() => void) | null = null;
    deps.definirFila.mockImplementationOnce(
      () => new Promise<QueueStatus>((resolve) => (liberar = () => resolve(status))),
    );
    const painel = new FilaPainel(deps);
    await painel.abrir();

    const primeiro = painel.mover(3, 2);
    await painel.mover(4, 2);
    (liberar as (() => void) | null)?.();
    await primeiro;

    expect(deps.definirFila).toHaveBeenCalledTimes(1);
  });

  it('mostra o erro do core e libera a fila quando mover falha', async () => {
    const deps = ordenada();
    deps.definirFila.mockRejectedValueOnce(new Error('engine fora'));
    const painel = new FilaPainel(deps);
    await painel.abrir();

    const enviou = await painel.mover(3, 2);

    expect(enviou).toBe(false);
    expect(painel.erro).toBe('engine fora');
    expect(painel.aviso).toBe('');
    expect(painel.ocupada).toBe(false);
    expect(painel.aberta).toBe(true);
  });

  it('remove uma próxima mantendo o índice e a origem', async () => {
    const deps = ordenada();
    const painel = new FilaPainel(deps);
    await painel.abrir();

    await painel.remover(3);

    expect(deps.definirFila).toHaveBeenCalledWith(['11', '12', '13', '15'], 1, origemDoAlbum);
    expect(painel.aviso).toBe('Faixa 14 removida da fila');
  });

  it('remove do histórico recuando o índice atual', async () => {
    const deps = ordenada();
    const painel = new FilaPainel(deps);
    await painel.abrir();

    await painel.remover(0);

    expect(deps.definirFila).toHaveBeenCalledWith(['12', '13', '14', '15'], 0, origemDoAlbum);
  });

  it('não remove a faixa atual', async () => {
    const deps = ordenada();
    const painel = new FilaPainel(deps);
    await painel.abrir();

    await painel.remover(1);

    expect(deps.definirFila).not.toHaveBeenCalled();
  });

  it('sem origem no snapshot, envia origem nula', async () => {
    const deps = dependencias(fila(['11', '12', '13'], 0));
    const painel = new FilaPainel(deps);
    await painel.abrir();

    await painel.mover(2, 1);

    expect(deps.definirFila).toHaveBeenCalledWith(['11', '13', '12'], 0, null);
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

  it('descreve o movimento com a posição entre as próximas', () => {
    expect(rotuloMovimento('Neblina', 2, 4)).toBe('Neblina movida para a posição 2 de 4 em A seguir');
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
      artistaId: null,
      album: null,
      albumId: null,
      imagemId: null,
      images: null,
      duracaoMs: null,
    };
    expect(tituloDoItem(item)).toBe('Faixa 77');
  });
});
