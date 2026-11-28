import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke }));
vi.mock('@tauri-apps/api/event', () => ({ emit: vi.fn(), listen: vi.fn() }));
vi.mock('../lib/tocador/Tocador.svelte', () => ({
  getTocador: () => ({
    atualizar: () => Promise.resolve(),
    tocarLista: () => Promise.resolve(true),
    faixaId: '',
    tocando: false,
    alternarReproducao: async () => undefined,
  }),
  setTocador: () => {},
}));

import type { LibraryItem, LibraryRecentAlbumEntry } from '../lib/ipc/types';
import { colecaoSync } from '../lib/colecaoSync.svelte';
import { RecentesAlbum } from '../lib/recentesAlbum.svelte';
import LibraryRecentes, {
  dataDoAlbumRecente,
  idsParaTocarRecente,
  itemDoRecente,
  rotaDoAlbumRecente,
  rotuloDoAlbumRecente,
  textoDaData,
} from './LibraryRecentes.svelte';

const fonte = readFileSync(new URL('./LibraryRecentes.svelte', import.meta.url), 'utf8');

function item(extra: Partial<LibraryItem> = {}): LibraryItem {
  return {
    type: 'album',
    id: 'album-1',
    title: 'Álbum Um',
    subtitle: 'Artista Alfa',
    imageId: 'alb/1',
    durationMs: null,
    explicit: false,
    quality: 'LOSSLESS',
    qualityTier: 'lossless',
    releaseDate: null,
    itemCount: 10,
    trackNumber: null,
    volumeNumber: null,
    artistId: 'artista-1',
    albumId: null,
    ...extra,
  };
}

function entrada(albumSaved: boolean, tracks?: LibraryItem[]): LibraryRecentAlbumEntry {
  return {
    album: item(),
    albumSaved,
    addedAt: 1_760_000_000_000,
    tracks,
  };
}

beforeEach(() => {
  colecaoSync.reiniciar();
});

describe('cartão de adição recente', () => {
  it('mapeia o álbum do contrato sem inventar campo', () => {
    expect(itemDoRecente(item())).toEqual({
      id: 'album-1',
      titulo: 'Álbum Um',
      subtitulo: 'Artista Alfa',
      imagemId: 'alb/1',
      tipo: 'album',
      artistaId: 'artista-1',
      albumId: null,
      explicito: false,
    });
  });

  it('título gravado como id não vira rótulo do cartão', () => {
    expect(itemDoRecente(item({ id: '3005', title: '3005' })).titulo).toBe('Título indisponível');
  });

  it('abre álbum salvo no detalhe completo e parcial na rota de curtidas', () => {
    expect(rotaDoAlbumRecente(entrada(true))).toBe('/detail/album-1?tipo=album');
    expect(rotaDoAlbumRecente(entrada(false, [item({ type: 'track', id: 'faixa-1' })]))).toBe(
      '/library/recentes/album-1',
    );
  });

  it('escapa o id do álbum na rota', () => {
    expect(rotaDoAlbumRecente(entrada(false, []))).toBe('/library/recentes/album-1');
    expect(rotaDoAlbumRecente({ ...entrada(true), album: item({ id: 'a/b' }) })).toBe(
      '/detail/a%2Fb?tipo=album',
    );
  });

  it('usa o estado do álbum e a contagem das faixas no selo', () => {
    expect(rotuloDoAlbumRecente(entrada(true))).toBe('Álbum salvo');
    expect(rotuloDoAlbumRecente(entrada(false, [item({ type: 'track' })]))).toBe(
      '1 faixa curtida',
    );
    expect(
      rotuloDoAlbumRecente(
        entrada(false, [item({ type: 'track', id: '1' }), item({ type: 'track', id: '2' })]),
      ),
    ).toBe('2 faixas curtidas');
  });
});

describe('selo e data de adição', () => {
  it('formata a data de adição em pt-BR, no fuso local', () => {
    expect(textoDaData(dataDoAlbumRecente(entrada(true)))).toMatch(
      /^Adicionado em \d{1,2} de \S+ de 2025$/,
    );
  });

  it('marca a variante do selo pelo estado do álbum', () => {
    const colecao = new RecentesAlbum({ listar: async () => ({ items: [], total: 0 }) });
    colecao.entradas = [
      entrada(true),
      entrada(false, [item({ type: 'track', id: 'faixa-1' })]),
    ];
    colecao.total = 2;
    const { body } = render(LibraryRecentes, { props: { colecao } });

    expect(body).toContain('data-selo="salvo"');
    expect(body).toContain('data-selo="curtidas"');
    expect(body).toContain('Álbum salvo');
    expect(body).toContain('1 faixa curtida');
  });

  it('álbum salvo com curtidas mostra os dois selos, sem esconder a contagem', () => {
    const colecao = new RecentesAlbum({ listar: async () => ({ items: [], total: 0 }) });
    colecao.entradas = [entrada(true, [item({ type: 'track', id: 'f1' })])];
    colecao.total = 1;
    const { body } = render(LibraryRecentes, { props: { colecao } });

    expect(body).toContain('data-selo="salvo"');
    expect(body).toContain('data-selo="curtidas"');
    expect(body).toContain('Álbum salvo');
    expect(body).toContain('1 faixa curtida');
  });

  it('escreve a data em um time com o ISO de addedAt', () => {
    const colecao = new RecentesAlbum({ listar: async () => ({ items: [], total: 0 }) });
    colecao.entradas = [entrada(true)];
    colecao.total = 1;
    const { body } = render(LibraryRecentes, { props: { colecao } });

    const achado = body.match(/<time datetime="([^"]+)">([^<]+)<\/time>/);

    expect(achado).not.toBeNull();
    expect(achado?.[1]).toBe(new Date(1_760_000_000_000).toISOString());
    expect(achado?.[2]).toMatch(/^Adicionado em \d{1,2} de \S+ de 2025$/);
  });

  it('não ordena, agrupa nem filtra as entradas', () => {
    expect(fonte).not.toContain('.sort(');
    expect(fonte).not.toContain('.filter(');
  });

  it('ids para tocar saem só das faixas curtidas, sem inventar', () => {
    expect(idsParaTocarRecente(entrada(false, [item({ type: 'track', id: 'f1' }), item({ type: 'track', id: 'f2' })]))).toEqual([
      'f1',
      'f2',
    ]);
    expect(idsParaTocarRecente(entrada(false, []))).toEqual([]);
    expect(idsParaTocarRecente(entrada(false))).toEqual([]);
  });
});

describe('estados de sincronização', () => {
  function vazia(): RecentesAlbum {
    return new RecentesAlbum({ listar: async () => ({ items: [], total: 0 }) });
  }

  it('mostra progresso com cancelar enquanto sincroniza', () => {
    colecaoSync.estado = 'sincronizando';

    const { body } = render(LibraryRecentes, { props: { colecao: vazia() } });

    expect(body).toContain('Sincronizando sua coleção…');
    expect(body).toContain('Cancelar');
  });

  it('pede login quando o sync falha sem sessão', () => {
    colecaoSync.estado = 'falha';
    colecaoSync.exigeLogin = true;
    colecaoSync.erro = 'sessão necessária';

    const { body } = render(LibraryRecentes, { props: { colecao: vazia() } });

    expect(body).toContain('Entre para sincronizar sua coleção');
    expect(body).toContain('href="#/auth"');
  });

  it('pede login quando a consulta falha sem sessão, sem falha técnica', () => {
    const colecao = vazia();
    colecao.codigo = 'unauthorized';

    const { body } = render(LibraryRecentes, { props: { colecao } });

    expect(body).toContain('Entre para sincronizar sua coleção');
    expect(body).toContain('href="#/auth"');
    expect(body).not.toContain('Tentar de novo');
  });

  it('mostra erro do sync com retry quando está vazia', () => {
    colecaoSync.estado = 'falha';
    colecaoSync.erro = 'rede caiu';

    const { body } = render(LibraryRecentes, { props: { colecao: vazia() } });

    expect(body).toContain('rede caiu');
    expect(body).toContain('Tentar de novo');
  });

  it('mostra vazio honesto depois do sync com zero itens', () => {
    colecaoSync.estado = 'sincronizado';

    const { body } = render(LibraryRecentes, { props: { colecao: vazia() } });

    expect(body).toContain('Nenhum álbum recente');
    expect(body).toContain('Você ainda não salvou álbuns');
  });
});

describe('tela de adições recentes', () => {
  it('renderiza uma única grade de álbuns em carregamento', () => {
    const colecao = new RecentesAlbum({ listar: async () => ({ items: [], total: 0 }) });
    colecao.carregando = true;
    const { body } = render(LibraryRecentes, { props: { colecao } });

    expect(body).toContain('Carregando álbuns…');
    expect(body).not.toContain('Carregando Músicas…');
  });

  it('não oferece o link Ver todas as coleções', () => {
    const colecao = new RecentesAlbum({ listar: async () => ({ items: [], total: 0 }) });
    colecao.carregando = true;
    const { body } = render(LibraryRecentes, { props: { colecao } });

    expect(body).not.toContain('Ver todas as coleções');
    expect(body).not.toContain('href="#/library"');
    expect(fonte).not.toContain('ver-colecoes');
  });

  it('desenha a capa estática do álbum pelo molde local, nunca o vídeo da capa', () => {
    const colecao = new RecentesAlbum({ listar: async () => ({ items: [], total: 0 }) });
    colecao.entradas = [entrada(true)];
    colecao.total = 1;
    const { body } = render(LibraryRecentes, { props: { colecao } });

    expect(body).toContain('<img');
    expect(body).toContain('image%2F320%2Falb%2F1');
    expect(body).not.toContain('video%2F');
    expect(fonte).toContain('images={MOLDE_DE_CAPA_LOCAL}');
    expect(fonte).not.toContain('videoCoverId');
  });

  it('cada cartão tem play com nome acessível pela fila existente', () => {
    const colecao = new RecentesAlbum({ listar: async () => ({ items: [], total: 0 }) });
    colecao.entradas = [entrada(true)];
    colecao.total = 1;
    const { body } = render(LibraryRecentes, { props: { colecao } });

    expect(body).toContain('aria-label="Reproduzir Álbum Um"');
    expect(fonte).toContain("aoTocar={() => void ouvir(entrada, 'ordem')}");
    expect(body).not.toContain('>Tocar<');
    expect(fonte).not.toContain('acoes-cartao');
  });

  it('vai direto ao conteúdo, com h1 visível no padrão da coleção e foco da rota', () => {
    const colecao = new RecentesAlbum({ listar: async () => ({ items: [], total: 0 }) });
    colecao.carregando = true;
    const { body } = render(LibraryRecentes, { props: { colecao } });

    expect(body).toContain('id="recentes-title"');
    expect(body).toContain('titulo-colecao');
    expect(body).toContain('data-focus-key="route-library-recentes"');
    expect(body).toContain('>Adições recentes</h1>');
    expect(body.match(/<h1/g)).toHaveLength(1);
    expect(fonte).not.toContain('tl-visualmente-oculto');
  });

  it('mostra a contagem da coleção sob o título', () => {
    const colecao = new RecentesAlbum({ listar: async () => ({ items: [], total: 0 }) });
    colecao.entradas = [entrada(true), entrada(false, [item({ type: 'track', id: 'f1' })])];
    colecao.total = 2;
    const { body } = render(LibraryRecentes, { props: { colecao } });

    expect(body).toContain('class="total');
    expect(body).toContain('>2 itens</p>');
  });

  it('erros de fila saem do dicionário, sem texto hardcoded', () => {
    expect(fonte).toContain('mensagemFilaVazia(dicio)');
    expect(fonte).toContain('mensagemDeFila(falha, dicio)');
    expect(fonte).not.toContain('Não há faixas para montar a fila.');
    expect(fonte).not.toContain('Não foi possível montar a fila.');
    expect(fonte).not.toContain('Sem conexão com o engine.');
  });

  it('o play do cartão recebe o estado ocupado', () => {
    expect(fonte).toContain("ocupado={ocupadoId === entrada.album.id}");
  });

  it('selo de curtidas usa tint com contorno, sem accent sólido', () => {
    const css = fonte.slice(fonte.indexOf('<style>'));

    expect(css).toContain('var(--tl-color-accent-tint)');
    expect(css).not.toContain('background-color: var(--tl-color-accent);');
    expect(css).toContain('font-size: var(--tl-type-caption-size)');
  });

  it('grade espelha a coleção, com container e fallback estreito', () => {
    const css = fonte.slice(fonte.indexOf('<style>'));

    expect(css).toContain('container: painel-colecao / inline-size');
    expect(css).toContain('@container painel-colecao (width <= 30rem)');
    expect(css).toContain('repeat(2, minmax(0, 1fr))');
  });

  it('mostra o que já está no banco local antes de sincronizar, sem repetir sozinho em falha', () => {
    expect(fonte.indexOf('colecao.carregarPrimeira()')).toBeLessThan(
      fonte.indexOf('colecaoSync.garantir()'),
    );
    expect(fonte).toContain('colecao.carregarPrimeira(true)');
    expect(fonte).toContain('colecaoSync.garantir()');
    expect(fonte).toContain('preparar()');
    expect(fonte).toContain('colecaoSync.cancelar()');
    expect(fonte).toContain('biblioteca.sincronizando');
    expect(fonte).toContain('entre-sincronizar');
  });

  it('usa uma única consulta de álbuns, sem seções por tipo', () => {
    expect(fonte).toContain('colecao.carregarPrimeira()');
    expect(fonte).not.toContain('libraryQuery');
    expect(fonte).not.toContain('SECOES_RECENTES');
    expect(fonte).not.toContain('LinhaFaixa');
    expect(fonte).toContain('tipo="album"');
    expect(fonte).toContain('rotuloDoAlbumRecente');
    expect(fonte).toContain('colecao.carregarMais()');
  });

  it('não usa HTML cru nem dado simulado', () => {
    expect(fonte).not.toContain('{@html}');
    expect(fonte).not.toContain('fake');
  });

  it('sem botão de fila no cabeçalho e sem embaralhar no cartão', () => {
    expect(fonte).not.toContain('Reproduzir');
    expect(fonte).not.toContain('Aleatório');
    expect(fonte).not.toContain('Embaralhar');
    expect(fonte).not.toContain("'aleatorio'");
    expect(fonte).toContain('reproduzirEntradaRecente');
    expect(fonte).not.toContain('Math.random');
    expect(fonte).not.toContain('.sort(');
    expect(fonte).not.toContain('.filter(');
  });

  it('o rótulo do cartão não mostra o id cru', () => {
    expect(fonte).toContain("titulo={rotuloDeTitulo(entrada.album.id, entrada.album.title)}");
    expect(fonte).toContain("titulo: rotuloDeTitulo(item.id, item.title)");
  });
});
