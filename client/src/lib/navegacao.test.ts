import { describe, expect, it } from 'vitest';
import { COLECAO, secoesVisiveis } from './navegacao';

describe('secoesVisiveis', () => {
  it('mostra principal e colecao quando logada', () => {
    const secoes = secoesVisiveis(true);

    expect(secoes.principal.length).toBeGreaterThan(0);
    expect(secoes.colecao.length).toBeGreaterThan(0);
  });

  it('a colecao da barra segue a ordem do dono e leva cada area para sua rota', () => {
    const colecao = secoesVisiveis(true).colecao;

    expect(colecao.map((item) => item.rotulo)).toEqual([
      'Adições recentes',
      'Artistas',
      'Álbuns',
      'Músicas',
    ]);
    expect(colecao.map((item) => item.rota)).toEqual([
      '/library/recentes',
      '/library/artistas',
      '/library/albuns',
      '/library/faixas',
    ]);
  });

  it('a colecao da barra nao carrega o restante da biblioteca', () => {
    const ids = COLECAO.map((item) => item.id);

    expect(ids).not.toContain('mixes');
    expect(ids).not.toContain('playlists');
    expect(ids).not.toContain('videos');
    expect(ids).not.toContain('compras');
    expect(ids).not.toContain('salvar');
    expect(ids).not.toContain('baixados');
  });

  it('cada area leva o icone pedido pelo dono', () => {
    const icones = Object.fromEntries(COLECAO.map((item) => [item.id, item.icone]));

    expect(icones).toEqual({
      recentes: 'recentes',
      artistas: 'artista',
      albuns: 'album',
      faixas: 'musica',
    });
  });

  it('nao existe item Biblioteca: o rotulo e do dominio', () => {
    expect(secoesVisiveis(true).colecao.some((item) => item.rotulo === 'Biblioteca')).toBe(false);
  });

  it('esconde a colecao quando deslogada', () => {
    expect(secoesVisiveis(false).colecao).toEqual([]);
  });

  it('mantem o principal identico nos dois estados', () => {
    expect(secoesVisiveis(false).principal).toEqual(secoesVisiveis(true).principal);
  });

  it('leva Explorar para a rota propria, nao para a busca', () => {
    const explorar = secoesVisiveis(true).principal.find((item) => item.rotulo === 'Explorar');

    expect(explorar?.rota).toBe('/explore');
  });

  it('leva Feed para a rota propria, com e sem sessao', () => {
    for (const logada of [false, true]) {
      const feed = secoesVisiveis(logada).principal.find((item) => item.rotulo === 'Feed');

      expect(feed?.rota).toBe('/feed');
    }
  });

  it('oferece entrar so quando deslogada', () => {
    const rotas = (logada: boolean) => secoesVisiveis(logada).rodape.map((d) => d.rota);

    expect(rotas(false)).toContain('/auth');
    expect(rotas(true)).not.toContain('/auth');
  });

  it('mantem ajustes nos dois estados', () => {
    expect(secoesVisiveis(true).rodape.map((d) => d.rota)).toContain('/settings');
    expect(secoesVisiveis(false).rodape.map((d) => d.rota)).toContain('/settings');
  });

  it('injeta a contagem do contrato so nas areas que existem', () => {
    const colecao = secoesVisiveis(true, {
      tracks: 213,
      albums: 224,
      artists: 261,
      playlists: 11,
      downloads: 4,
    }).colecao;

    const contagem = (rotulo: string) =>
      colecao.find((item) => item.rotulo === rotulo)?.contagem ?? null;

    expect(contagem('Álbuns')).toBe(224);
    expect(contagem('Artistas')).toBe(261);
    expect(contagem('Músicas')).toBe(213);
    expect(contagem('Adições recentes')).toBeNull();
  });

  it('sem estatistica nao inventa contagem', () => {
    expect(secoesVisiveis(true).colecao.every((item) => item.contagem == null)).toBe(true);
  });
});


