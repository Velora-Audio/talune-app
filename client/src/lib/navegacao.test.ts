import { describe, expect, it } from 'vitest';
import { COLECAO_PADRAO, dividirColecao, secoesVisiveis } from './navegacao';

describe('secoesVisiveis', () => {
  it('mostra principal e colecao quando logada', () => {
    const secoes = secoesVisiveis(true);

    expect(secoes.principal.length).toBeGreaterThan(0);
    expect(secoes.colecao.length).toBeGreaterThan(0);
  });

  it('a colecao segue a ordem do dono e leva cada area para sua rota', () => {
    const colecao = secoesVisiveis(true).colecao;

    expect(colecao.map((item) => item.rotulo)).toEqual([
      'Mixes e rádios',
      'Playlists',
      'Álbuns',
      'Faixas',
      'Vídeos',
      'Artistas',
      'Compras',
      'Salvar para depois',
      'Baixados',
    ]);
    expect(colecao.find((item) => item.rotulo === 'Álbuns')?.rota).toBe('/library/albuns');
  });

  it('a colecao padrao mostra as quatro primeiras areas na ordem do dono', () => {
    expect(COLECAO_PADRAO).toEqual(['mixes', 'playlists', 'albuns', 'faixas']);

    const { visiveis } = dividirColecao(secoesVisiveis(true).colecao);

    expect(visiveis.map((item) => item.rotulo)).toEqual([
      'Mixes e rádios',
      'Playlists',
      'Álbuns',
      'Faixas',
    ]);
  });

  it('as areas restantes ficam no grupo oculto', () => {
    const { ocultos } = dividirColecao(secoesVisiveis(true).colecao);

    expect(ocultos.map((item) => item.rotulo)).toEqual([
      'Vídeos',
      'Artistas',
      'Compras',
      'Salvar para depois',
      'Baixados',
    ]);
  });

  it('cada area leva o icone pedido pelo dono', () => {
    const icones = Object.fromEntries(
      secoesVisiveis(true).colecao.map((item) => [item.id, item.icone]),
    );

    expect(icones).toEqual({
      mixes: 'radio',
      playlists: 'lista-musica',
      albuns: 'album',
      faixas: 'musica',
      videos: 'video',
      artistas: 'artista',
      compras: 'compras',
      salvar: 'salvar',
      baixados: 'baixados',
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
    expect(contagem('Faixas')).toBe(213);
    expect(contagem('Playlists')).toBe(11);
    expect(contagem('Baixados')).toBe(4);
    expect(contagem('Mixes e rádios')).toBeNull();
  });

  it('sem estatistica nao inventa contagem', () => {
    expect(secoesVisiveis(true).colecao.every((item) => item.contagem == null)).toBe(true);
  });
});
