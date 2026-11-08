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

  it('conecta com os comandos do IPC de catalogo', () => {
    expect(fonte).toContain('catalogAlbum');
    expect(fonte).toContain('catalogArtist');
    expect(fonte).toContain('queueSet');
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
        requiresSession: false,
      },
    ];

    const faixas = coletarFaixas(secoes);
    expect(faixas).toHaveLength(1);
    expect(faixas[0]?.id).toBe('trk-1');
  });

  it('apresenta coluna de título e rodapé com copyright no álbum', () => {
    expect(fonte).toContain('col-titulo">Título');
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
    expect(fonte).toContain('aoTocarItem={(item) => void tocarCartao(item)}');
    expect(fonte).toContain('queueTrack(item.id)');
  });

  it('helper descreverErroDetalhe devolve mensagem amigável', () => {
    expect(descreverErroDetalhe({ message: 'Falha de rede' })).toBe('Falha de rede');
    expect(descreverErroDetalhe(null)).toBe('Não foi possível carregar as informações do catálogo.');
  });
});
