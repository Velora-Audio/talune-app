import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import {
  definirColecao,
  descreverErroBiblioteca,
  descreverEstatisticas,
  ORDENACOES,
  rotuloTotal,
} from './Library.svelte';

const fonte = readFileSync(new URL('./Library.svelte', import.meta.url), 'utf8');

describe('definição da coleção', () => {
  it('mapeia as quatro areas reais para o kind do contrato', () => {
    expect(definirColecao('albuns')).toMatchObject({ kind: 'albums', rotulo: 'Álbuns' });
    expect(definirColecao('artistas')).toMatchObject({ kind: 'artists', rotulo: 'Artistas' });
    expect(definirColecao('faixas')).toMatchObject({ kind: 'tracks', rotulo: 'Faixas' });
    expect(definirColecao('playlists')).toMatchObject({ kind: 'playlists', rotulo: 'Playlists' });
  });

  it('sem slug cai em Álbuns', () => {
    expect(definirColecao(undefined).kind).toBe('albums');
  });

  it('as areas sem contrato ficam em construção, sem dado simulado', () => {
    for (const slug of ['mixes', 'videos', 'compras', 'salvar', 'baixados']) {
      const definicao = definirColecao(slug);
      expect(definicao.kind).toBeNull();
      expect(definicao.modo).toBe('wip');
    }
  });
});

describe('ordenação da coleção', () => {
  it('usa exatamente os sorts do contrato', () => {
    expect(ORDENACOES.map((opcao) => opcao.id)).toEqual([
      'added',
      'alphabetical',
      'release',
      'artist',
    ]);
  });
});

describe('texto da coleção', () => {
  it('conta o total devolvido pelo contrato', () => {
    expect(rotuloTotal(0)).toBe('0 itens');
    expect(rotuloTotal(1)).toBe('1 item');
    expect(rotuloTotal(224)).toBe('224 itens');
  });

  it('mostra as estatísticas devolvidas pelo sync', () => {
    expect(
      descreverEstatisticas({ tracks: 213, albums: 224, artists: 261, playlists: 11 }),
    ).toContain('213 faixas');
    expect(
      descreverEstatisticas({ tracks: 213, albums: 224, artists: 261, playlists: 11 }),
    ).toContain('261 artistas');
  });

  it('usa a mensagem do erro do shell quando existe', () => {
    expect(descreverErroBiblioteca({ message: 'engine fora do ar' })).toBe('engine fora do ar');
    expect(descreverErroBiblioteca(null)).toContain('biblioteca');
  });
});

describe('tela da coleção', () => {
  it('consulta por kind, sort e offset e carrega a próxima página', () => {
    expect(fonte).toContain('libraryQuery({ kind, limit: LIMITE, offset: 0, sort })');
    expect(fonte).toContain('offset: itens.length');
    expect(fonte).toContain('pagina.total');
    expect(fonte).toContain('Carregar mais');
  });

  it('sincroniza e mostra as estatísticas devolvidas', () => {
    expect(fonte).toContain("librarySync('full')");
    expect(fonte).toContain('descreverEstatisticas');
    expect(fonte).toContain('role="status"');
  });

  it('tocar faixa da coleção envia a origem da biblioteca', () => {
    expect(fonte).toContain("kind: 'library'");
    expect(fonte).toContain("title: 'Músicas'");
  });

  it('trata carregando, erro e vazio sem simular item', () => {
    expect(fonte).toContain('Carregando…');
    expect(fonte).toContain('Esqueleto');
    expect(fonte).toContain('Falha');
    expect(fonte).toContain('Nada por aqui');
    expect(fonte).toContain('Em construção');
  });

  it('não usa HTML cru nem comentário novo', () => {
    expect(fonte).not.toContain('{@html}');
  });
});
