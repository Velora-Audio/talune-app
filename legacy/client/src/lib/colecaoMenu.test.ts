import { describe, expect, it } from 'vitest';
import {
  ACAO_ALBUM,
  ACAO_ARTISTA,
  ACAO_TOCAR,
  destinoDaAcaoDoMenu,
  entradasDoMenuFaixa,
} from './colecaoMenu';
import { apenasItens } from '../components/comum/MenuContexto.svelte';

const completa = { id: 't1', albumId: 'a/1', artistId: 'ar 1' };

describe('menu da faixa da coleção', () => {
  it('oferece tocar e os dois destinos, todos habilitados quando o contrato informa', () => {
    const itens = apenasItens(entradasDoMenuFaixa(completa));

    expect(itens.map((item) => item.id)).toEqual([ACAO_TOCAR, ACAO_ALBUM, ACAO_ARTISTA]);
    expect(itens.every((item) => !item.desabilitado)).toBe(true);
  });

  it('desabilita com motivo o destino que o contrato não informou', () => {
    const itens = apenasItens(entradasDoMenuFaixa({ id: 't1', albumId: null, artistId: null }));

    const album = itens.find((item) => item.id === ACAO_ALBUM);
    const artista = itens.find((item) => item.id === ACAO_ARTISTA);
    expect(album?.desabilitado).toBe(true);
    expect(album?.motivo).toContain('álbum');
    expect(artista?.desabilitado).toBe(true);
    expect(artista?.motivo).toContain('artista');
    expect(itens.find((item) => item.id === ACAO_TOCAR)?.desabilitado).toBeFalsy();
  });

  it('monta o destino do álbum com a faixa selecionada e o do artista', () => {
    expect(destinoDaAcaoDoMenu(ACAO_ALBUM, completa)).toBe(
      '#/detail/a%2F1?tipo=album&faixa=t1',
    );
    expect(destinoDaAcaoDoMenu(ACAO_ARTISTA, completa)).toBe('#/detail/ar%201?tipo=artist');
  });

  it('tocar não navega e destino ausente não vira rota', () => {
    expect(destinoDaAcaoDoMenu(ACAO_TOCAR, completa)).toBeNull();
    expect(destinoDaAcaoDoMenu(ACAO_ALBUM, { id: 't1', albumId: null, artistId: null })).toBeNull();
  });
});
