import { describe, expect, it } from 'vitest';
import {
  destinoDaOrigem,
  linhaDaOrigem,
  origemDaBusca,
  origemDaColecao,
  origemDaSecao,
} from './origem';

describe('linhaDaOrigem', () => {
  it('biblioteca inteira mostra Músicas com nota', () => {
    expect(linhaDaOrigem({ kind: 'library', title: 'Músicas' })).toEqual({
      icone: '♪',
      texto: 'Músicas',
    });
  });

  it('busca mostra Busca com nota', () => {
    expect(linhaDaOrigem(origemDaBusca())).toEqual({ icone: '♪', texto: 'Busca' });
  });

  it('álbum mostra o título com disco', () => {
    const origem = origemDaColecao('album', 'alb-7', 'Maré de Vidro');

    expect(linhaDaOrigem(origem)).toEqual({ icone: '◉', texto: 'Maré de Vidro' });
  });

  it('artista, playlist e seção mostram o título com nota', () => {
    expect(linhaDaOrigem(origemDaColecao('artist', 'art-3', 'Íris Cobalto'))).toEqual({
      icone: '♪',
      texto: 'Íris Cobalto',
    });
    expect(linhaDaOrigem(origemDaColecao('playlist', 'pl-9', 'Rádio Talune'))).toEqual({
      icone: '♪',
      texto: 'Rádio Talune',
    });
    expect(linhaDaOrigem(origemDaSecao('Feito para você'))).toEqual({
      icone: '♪',
      texto: 'Feito para você',
    });
  });

  it('vídeo e faixa não viram origem de coleção', () => {
    expect(origemDaColecao('video', 'vid-1', 'Clipe')).toBeNull();
    expect(origemDaColecao('track', 'trk-1', 'Faixa')).toBeNull();
  });

  it('sem origem não inventa linha', () => {
    expect(linhaDaOrigem(null)).toBeNull();
    expect(linhaDaOrigem(undefined)).toBeNull();
  });

  it('origem sem título não inventa linha', () => {
    expect(linhaDaOrigem({ kind: 'album', title: '  ' })).toBeNull();
  });

  it('kind fora da tabela não inventa linha', () => {
    expect(linhaDaOrigem({ kind: 'desconhecida', title: 'Algo' })).toBeNull();
  });
});

describe('destinoDaOrigem', () => {
  it('álbum, artista e playlist levam para a página do item', () => {
    expect(destinoDaOrigem(origemDaColecao('album', 'alb 7', 'Maré'))).toBe(
      '#/detail/alb%207?tipo=album',
    );
    expect(destinoDaOrigem(origemDaColecao('artist', 'art-3', 'Íris'))).toBe(
      '#/detail/art-3?tipo=artist',
    );
    expect(destinoDaOrigem(origemDaColecao('playlist', 'pl-9', 'Mix'))).toBe(
      '#/detail/pl-9?tipo=playlist',
    );
  });

  it('biblioteca e busca levam para as rotas da coleção', () => {
    expect(destinoDaOrigem({ kind: 'library', title: 'Músicas' })).toBe('#/library');
    expect(destinoDaOrigem(origemDaBusca())).toBe('#/search');
  });

  it('sem item tipado não vira link', () => {
    expect(destinoDaOrigem(origemDaSecao('Feito para você'))).toBeNull();
    expect(destinoDaOrigem(null)).toBeNull();
  });
});
