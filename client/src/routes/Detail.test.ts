import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { coletarFaixas, descreverErroDetalhe } from './Detail.svelte';
import type { CatalogDetailSection } from '../lib/ipc/types';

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
    expect(fonte).toContain('Músicas mais populares');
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
    expect(fonte).toContain('esqueleto');
    expect(fonte).toContain('role="alert"');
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
    expect(fonte).toContain('colunas={ehPlaylist || ehArtista}');
    expect(fonte).toContain('<CabecalhoColunas />');
  });

  it('ver tudo de cada seção do artista navega para a página dedicada', () => {
    expect(fonte).toContain('verTudoDaSecao');
    expect(fonte).toContain('rotaDaSecao');
    expect(fonte).toContain("'top_tracks'");
    expect(fonte).toContain('verTudo={verTudoDaSecao(secao.id)}');
    expect(fonte).not.toContain('expandirPopulares');
  });

  it('destaca o lançamento recente vindo da data do core', () => {
    expect(fonte).toContain('Lançamento recente');
    expect(fonte).toContain('lancamentoRecente(secoes)');
    expect(fonte).toContain('formatarDataLancamento(lancamento?.releaseDate)');
  });
});
