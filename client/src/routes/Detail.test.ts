import { readFileSync } from 'node:fs';
import { describe, expect, it, vi } from 'vitest';

vi.mock('../lib/ipc/commands', () => ({
  catalogAlbum: vi.fn(),
  catalogAlbumCredits: vi.fn(),
  catalogArtist: vi.fn(),
  catalogPlaylist: vi.fn(),
  playlistDelete: vi.fn(),
  playlistUpdate: vi.fn(),
  queuePlay: vi.fn(),
  queueTrack: vi.fn(),
  librarySave: vi.fn(),
  libraryRemove: vi.fn(),
}));

import { libraryRemove, librarySave } from '../lib/ipc/commands';
import { salvos } from '../lib/salvos.svelte';
import {
  coletarFaixas,
  descreverErroDetalhe,
  idsNumericosParaReordem,
  nomesDosCreditos,
  ordemAposMover,
  ordemAposSoltar,
} from './Detail.svelte';
import type {
  CatalogCreditContributor,
  CatalogDetailSection,
  LibrarySaveResult,
} from '../lib/ipc/types';

function respostaSalva(saved: boolean): LibrarySaveResult {
  return { kind: 'artist', id: 'art-1', saved };
}

const fonte = readFileSync(new URL('./Detail.svelte', import.meta.url), 'utf8');

describe('tela de detalhe (album e artista)', () => {
  it('contém os componentes canônicos de visualização', () => {
    expect(fonte).toContain('CabecalhoAlbum');
    expect(fonte).toContain('CabecalhoArtista');
    expect(fonte).toContain('LinhaFaixa');
    expect(fonte).toContain('Trilho');
  });

  it('passa a duração total ao cabeçalho do álbum', () => {
    expect(fonte).toContain('durationMs={itemPrincipal?.durationMs}');
  });

  it('só a página do artista tem título de seção de faixas', () => {
    expect(fonte).not.toContain('secaoFaixas.title}</h2>');
    expect(fonte).toContain('detalhe.populares');
  });

  it('conecta com os comandos do IPC de catalogo', () => {
    expect(fonte).toContain('catalogAlbum');
    expect(fonte).toContain('catalogArtist');
    expect(fonte).toContain('catalogPlaylist');
    expect(fonte).toContain('tocador.tocarLista(');
    expect(fonte).toContain('tocador.tocarEmbaralhado(');
  });

  it('não embaralha nem adivinha tipo pelo id na UI', () => {
    expect(fonte).not.toContain('Math.random');
    expect(fonte).not.toContain("startsWith('art')");
    expect(fonte).not.toContain("includes('alb-')");
    expect(fonte).not.toContain('fake-art-01');
    expect(fonte).not.toContain('queuePlay(ids');
  });

  it('gerencia estados de carregamento e erro', () => {
    expect(fonte).toContain('Esqueleto');
    expect(fonte).toContain('Falha');
    expect(fonte).toContain('Vazio');
  });

  it('helper coletarFaixas extrai as faixas da seção correspondente', () => {
    const secoes: CatalogDetailSection[] = [
      {
        id: 'tracks',
        kind: 'tracks',
        title: 'Faixas',
        subtitle: null,
        layout: 'list',
        items: [
          {
            type: 'track',
            id: 'trk-1',
            title: 'Faixa 1',
            subtitle: null,
            imageId: null,
            quality: null,
            durationMs: 180000,
            trackNumber: 1,
            volumeNumber: 1,
            releaseDate: null,
            itemCount: null,
            explicit: false,
            available: true,
            artistId: null,
            albumId: null,
            description: null,
          },
        ],
        nextCursor: null,
        total: null,
        requiresSession: false,
      },
    ];

    const faixas = coletarFaixas(secoes);
    expect(faixas).toHaveLength(1);
    expect(faixas[0]?.id).toBe('trk-1');
  });

  it('lista sem cabeçalho de colunas e rodapé com copyright no álbum', () => {
    expect(fonte).not.toContain('grade-cabecalho');
    expect(fonte).toContain('rodape-album');
    expect(fonte).toContain('copyright');
    expect(fonte).toContain('embaralharFaixas');
  });

  it('faixa vinda de cartão abre o álbum com a faixa destacada', () => {
    expect(fonte).toContain('destinoFaixaNoAlbum');
    expect(fonte).toContain('destacada');
    expect(fonte).toContain("get('faixa')");
  });

  it('capa do trilho toca no hover sem sair da página', () => {
    expect(fonte).toContain('tocarCartao');
    expect(fonte).toContain('aoTocarItem={(item) => void tocarCartao(item, secao.title)}');
    expect(fonte).toContain('queueTrack(item.id)');
  });

  it('helper descreverErroDetalhe devolve mensagem amigável', () => {
    expect(descreverErroDetalhe({ message: 'Falha de rede' })).toBe('Falha de rede');
    expect(descreverErroDetalhe(null)).toBe('Não foi possível carregar as informações do catálogo.');
  });

  it('carrega playlists pelo endpoint próprio com fallback encadeado', () => {
    expect(fonte).toContain("rotaTipo === 'playlist'");
    expect(fonte).toContain('catalogPlaylist(rotaId)');
    expect(fonte).toContain('catalogPlaylist(item.id)');
  });

  it('seleciona a faixa vinda da url e alterna o play da faixa atual', () => {
    expect(fonte).toContain('selecionada = faixaId');
    expect(fonte).toContain('selecionada={faixa.id === selecionada}');
    expect(fonte).toContain('alvo.id === tocador.faixaId');
    expect(fonte).toContain('tocador.alternarReproducao()');
  });

  it('numeração só em álbum e cabeçalho de colunas só em playlist e mix', () => {
    expect(fonte).toContain('numero={ehAlbum ?');
    expect(fonte).toContain('colunas={ehPlaylist}');
    expect(fonte).toContain('<CabecalhoColunas />');
  });

  it('ver tudo de cada seção do artista navega para a página dedicada', () => {
    expect(fonte).toContain('verTudoDaSecao');
    expect(fonte).toContain('rotaDaSecao');
    expect(fonte).toContain("'top_tracks'");
    expect(fonte).toContain('verTudo={verTudoDaSecao(secao.id)}');
    expect(fonte).not.toContain('expandirPopulares');
  });

  it('destaca o lançamento recente só pela seção latest_release do core', () => {
    expect(fonte).toContain('secaoLancamento(secoes)');
    expect(fonte).toContain('SECAO_LANCAMENTO_RECENTE');
    expect(fonte).not.toContain('lancamentoRecente');
    expect(fonte).not.toContain('estaNosUltimosDias');
    expect(fonte).not.toContain('90');
  });

  it('coloca lançamento e músicas populares na mesma faixa de duas colunas', () => {
    expect(fonte).toContain('destaques-artista');
    expect(fonte).toContain('destaques-grade');
    expect(fonte).toContain('data-sem-lancamento');
    expect(fonte).toContain('faixas-populares');
    expect(fonte).toContain('<FaixaPopular');
    expect(fonte).toContain('@container');
  });

  it('não repete a seção latest_release nos trilhos adicionais', () => {
    expect(fonte).toContain('s.id !== SECAO_LANCAMENTO_RECENTE');
  });

  it('playlist salva pelo coração do cabeçalho com otimismo do salvos', () => {
    expect(fonte).toContain("salvos.alternar('playlist'");
    expect(fonte).toContain('aoFavoritar={');
    expect(fonte).toContain("salvos.estado('playlist'");
    expect(fonte).toContain("salvos.pendente('playlist'");
  });

  it('salvar sem sessão vira convite de login, não falha crua', () => {
    expect(fonte).toContain("salvos.codigo === 'unauthorized'");
    expect(fonte).toContain('#/auth');
  });

  it('cabeçalho de álbum recebe o embaralhar local com a origem da página', () => {
    expect(fonte).toContain('aoEmbaralhar={() => embaralharFaixas(faixas)}');

    const inicio = fonte.indexOf('async function embaralharFaixas');
    const bloco = fonte.slice(inicio, fonte.indexOf('function itensDe', inicio));

    expect(inicio).toBeGreaterThan(-1);
    expect(bloco).toContain('tocador.tocarEmbaralhado(');
    expect(bloco).toContain('origemDaPagina');
  });

  it('cabeçalho de artista embaralha pelo escopo do core com o id da página', () => {
    expect(fonte).toContain('aoEmbaralhar={embaralharArtista}');
    expect(fonte).toContain('tocador.tocarArtistaEmbaralhado(');
    expect(fonte).toContain('idDoArtista');
  });

  it('playlist mostra so o dono que o wire manda, sem dono inventado', () => {
    expect(fonte).toContain('artista={artistaDoCabecalho}');
    expect(fonte).toContain("(itemPrincipal?.subtitle ?? '')");
    expect(fonte).not.toContain(
      "artista={itemPrincipal?.subtitle ?? t(dicio, 'detalhe.varios-artistas')}",
    );
  });

  it('copyright do rodape fica so no album, dono de playlist nao vira copyright', () => {
    expect(fonte).toMatch(/\{#if ehAlbum\}\s*<p class="copyright"/);
  });

  it('carrega resenha e créditos do álbum em chamada separada com geração', () => {
    expect(fonte).toContain('catalogAlbumCredits');
    expect(fonte).toContain('carregarCreditos');
    expect(fonte).toContain('pedido === pedidoAtual');
  });

  it('só mostra resenha e créditos quando há conteúdo', () => {
    expect(fonte).toContain('detalhe.resenha.titulo');
    expect(fonte).toContain('detalhe.resenha.fonte');
    expect(fonte).toContain('detalhe.creditos.titulo');
    expect(fonte).toContain('creditos.review');
    expect(fonte).toContain('creditos.roles');
    expect(fonte).toContain('ehAlbum');
  });

  it('mostra a bio do artista quando a página traz descrição', () => {
    expect(fonte).toContain('detalhe.bio.titulo');
    expect(fonte).toContain('bioDoArtista');
    expect(fonte).toContain('itemPrincipal?.description');
  });

  it('helper nomesDosCreditos junta os nomes com vírgula', () => {
    const contribuidores: CatalogCreditContributor[] = [
      { name: 'Ana', artistId: '7' },
      { name: 'Bia', artistId: null },
    ];
    expect(nomesDosCreditos(contribuidores)).toBe('Ana, Bia');
    expect(nomesDosCreditos([])).toBe('');
  });
});

describe('seguir artista', () => {
  it('passa o seguir ao cabeçalho chamando o toggle de salvos do artista', () => {
    expect(fonte).toContain('aoSeguir={alternarArtista}');
    expect(fonte).toContain("salvos.alternar('artist', idDoArtista");
    expect(fonte).toContain("salvos.estado('artist', idDoArtista");
    expect(fonte).toContain("salvos.pendente('artist', idDoArtista");
    expect(fonte).toContain('seguindo={artistaSalvo}');
    expect(fonte).toContain('seguirDesabilitado=');
  });

  it('clicar em Seguir salva o artista e clicar de novo remove', async () => {
    salvos.esquecer();
    vi.mocked(librarySave).mockReset();
    vi.mocked(libraryRemove).mockReset();
    vi.mocked(librarySave).mockResolvedValue(respostaSalva(true));
    vi.mocked(libraryRemove).mockResolvedValue(respostaSalva(false));

    await salvos.alternar('artist', 'art-1', false);

    expect(vi.mocked(librarySave)).toHaveBeenCalledWith('artist', 'art-1');
    expect(vi.mocked(libraryRemove)).not.toHaveBeenCalled();
    expect(salvos.estado('artist', 'art-1', false)).toBe(true);

    await salvos.alternar('artist', 'art-1', true);

    expect(vi.mocked(libraryRemove)).toHaveBeenCalledWith('artist', 'art-1');
    expect(salvos.estado('artist', 'art-1', true)).toBe(false);
    salvos.esquecer();
  });
});

describe('reordenar playlist (lote B)', () => {
  it('move a faixa com trava nas pontas', () => {
    expect(ordemAposMover(['a', 'b', 'c'], 'b', -1)).toEqual(['b', 'a', 'c']);
    expect(ordemAposMover(['a', 'b', 'c'], 'b', 1)).toEqual(['a', 'c', 'b']);
    expect(ordemAposMover(['a', 'b'], 'a', -1)).toEqual(['a', 'b']);
    expect(ordemAposMover(['a', 'b'], 'x', 1)).toEqual(['a', 'b']);
  });

  it('soltar move a faixa para antes do alvo', () => {
    expect(ordemAposSoltar(['a', 'b', 'c'], 'c', 'a')).toEqual(['c', 'a', 'b']);
    expect(ordemAposSoltar(['a', 'b'], 'a', 'a')).toEqual(['a', 'b']);
    expect(ordemAposSoltar(['a', 'b'], 'x', 'a')).toEqual(['a', 'b']);
  });

  it('só reordena com ids numéricos do core', () => {
    expect(idsNumericosParaReordem(['1', '2'])).toEqual([1, 2]);
    expect(idsNumericosParaReordem(['1', 'x'])).toBeNull();
    expect(idsNumericosParaReordem([])).toEqual([]);
  });

  it('playlist própria ganha grips e chama o reorder do contrato', () => {
    expect(fonte).toContain('playlistReorder');
    expect(fonte).toContain('playlist.reordem.subir');
    expect(fonte).toContain('playlist.reordem.descer');
    expect(fonte).toContain('playlist.reordem.erro');
    expect(fonte).toContain('draggable="true"');
    expect(fonte).toContain('ehPlaylist');
  });
});

describe('capa da playlist (lote B)', () => {
  it('diálogo de edição ganha campo de imagem só para playlist', () => {
    expect(fonte).toContain('DialogoCapa');
    expect(fonte).toContain('playlistDefinirCapa');
    expect(fonte).toContain('playlist.capa.titulo');
  });
});

describe('compartilhar (modal)', () => {
  it('monta o ModalCompartilhar sem stub', () => {
    expect(fonte).not.toContain('USAR_MODAL_LOTE_A');
    expect(fonte).toContain('ModalCompartilhar');
    expect(fonte).toContain('link={textoLink}');
  });

  it('cabeçalho do artista recebe o modal; álbum e playlist usam o da página', () => {
    expect(fonte).toContain('compartilharAberto={compartilharAberto}');
    expect(fonte).toContain('{#if compartilharAberto && !ehArtista}');
  });
});

describe('link de créditos (lote B)', () => {
  it('álbum aponta para a rota de créditos do lote A', () => {
    expect(fonte).toContain('/creditos/');
  });
});
