import { describe, expect, it } from 'vitest';
import type { EntradaFila, ItemFila } from '../../lib/fila/filaPainel.svelte';
import { apenasItens } from '../comum/MenuContexto.svelte';
import { entradasDoMenu, rotaDoAlbum, rotaDoArtista } from './menuFaixa';

function item(parcial: Partial<ItemFila> = {}): ItemFila {
  return {
    id: '11',
    titulo: 'Fio de Luz',
    artista: 'Íris Cobalto',
    artistaId: '30',
    album: 'Maré de Vidro',
    albumId: '20',
    imagemId: null,
    images: null,
    duracaoMs: null,
    ...parcial,
  };
}

function entrada(indice: number, parcial: Partial<ItemFila> = {}): EntradaFila {
  return { item: item(parcial), indice, chave: `11#${indice}` };
}

function ids(entradas: ReturnType<typeof entradasDoMenu>): string[] {
  return apenasItens(entradas).map((candidato) => candidato.id);
}

const fila = { indiceAtual: 2, total: 6 };

describe('rotas da faixa', () => {
  it('abre o álbum com a faixa destacada e o artista pelo tipo', () => {
    expect(rotaDoAlbum(item())).toBe('/detail/20?tipo=album&faixa=11');
    expect(rotaDoArtista(item())).toBe('/detail/30?tipo=artist');
  });

  it('escapa o id e recusa quando o campo não veio', () => {
    expect(rotaDoAlbum(item({ albumId: 'a/b', id: 'x y' }))).toBe(
      '/detail/a%2Fb?tipo=album&faixa=x%20y',
    );
    expect(rotaDoAlbum(item({ albumId: null }))).toBeNull();
    expect(rotaDoArtista(item({ artistaId: null }))).toBeNull();
  });
});

describe('menu da faixa da fila', () => {
  it('próxima do meio: tocar, mover nos dois sentidos, remover, álbum e artista', () => {
    expect(ids(entradasDoMenu(entrada(4), fila))).toEqual([
      'tocar',
      'mover-cima',
      'mover-baixo',
      'remover',
      'abrir-album',
      'abrir-artista',
    ]);
    expect(apenasItens(entradasDoMenu(entrada(4), fila))[0]?.rotulo).toBe('Tocar agora');
  });

  it('a primeira próxima não sobe e a última não desce', () => {
    expect(ids(entradasDoMenu(entrada(3), fila))).not.toContain('mover-cima');
    expect(ids(entradasDoMenu(entrada(3), fila))).toContain('mover-baixo');
    expect(ids(entradasDoMenu(entrada(5), fila))).toContain('mover-cima');
    expect(ids(entradasDoMenu(entrada(5), fila))).not.toContain('mover-baixo');
  });

  it('histórico toca de novo e navega, sem mover nem remover da fila', () => {
    const menu = entradasDoMenu(entrada(0), fila, 'historico');

    expect(ids(menu)).toEqual(['tocar', 'abrir-album', 'abrir-artista']);
    expect(apenasItens(menu)[0]?.rotulo).toBe('Tocar de novo');
  });

  it('histórico sem albumId nem artistaId oferece só tocar', () => {
    const menu = entradasDoMenu(
      entrada(0, { albumId: null, artistaId: null }),
      fila,
      'historico',
    );

    expect(ids(menu)).toEqual(['tocar']);
  });

  it('a faixa atual só oferece navegação, nunca remover nem mover', () => {
    expect(ids(entradasDoMenu(entrada(2), fila))).toEqual(['abrir-album', 'abrir-artista']);
  });

  it('sem álbum e sem artista a faixa atual fica sem menu', () => {
    const menu = entradasDoMenu(entrada(2, { albumId: null, artistaId: null }), fila);

    expect(menu).toEqual([]);
  });

  it('separa as ações da fila das de navegação só quando há as duas', () => {
    const completo = entradasDoMenu(entrada(4), fila);
    const semNavegacao = entradasDoMenu(entrada(4, { albumId: null, artistaId: null }), fila);

    expect(completo.filter((entradaMenu) => entradaMenu.tipo === 'separador')).toHaveLength(1);
    expect(semNavegacao.filter((entradaMenu) => entradaMenu.tipo === 'separador')).toHaveLength(0);
  });
});
