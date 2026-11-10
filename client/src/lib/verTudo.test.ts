import { describe, expect, it } from 'vitest';
import {
  ROTA_MIXES,
  TITULO_PADRAO_VER_TUDO,
  destinoDaSecaoHome,
  destinoDoItem,
  itemDaListagem,
  lerVerTudo,
  mesclarListagem,
  secaoDoCursor,
  rotaVerTudo,
} from './verTudo';

describe('rotaVerTudo', () => {
  it('leva o cursor opaco e o título da seção na querystring da rota', () => {
    expect(rotaVerTudo('cur 1/2?x', 'Álbuns em destaque')).toBe(
      '#/view-all?cursor=cur+1%2F2%3Fx&titulo=%C3%81lbuns+em+destaque',
    );
  });

  it('volta intacta pelo leitor, com qualquer caractere do cursor', () => {
    const cursor = 'a=b&c=d%20e+f/g?h#i';
    const querystring = rotaVerTudo(cursor, 'Para você').split('?')[1] ?? '';

    expect(lerVerTudo(querystring)).toEqual({ cursor, titulo: 'Para você' });
  });
});

describe('lerVerTudo', () => {
  it('devolve cursor nulo sem cursor ou com cursor em branco', () => {
    expect(lerVerTudo('')).toEqual({ cursor: null, titulo: TITULO_PADRAO_VER_TUDO });
    expect(lerVerTudo(null)).toEqual({ cursor: null, titulo: TITULO_PADRAO_VER_TUDO });
    expect(lerVerTudo('cursor=%20&titulo=X')).toEqual({ cursor: null, titulo: 'X' });
  });

  it('cai no título padrão quando a seção não diz o nome', () => {
    expect(lerVerTudo('cursor=c1')).toEqual({ cursor: 'c1', titulo: TITULO_PADRAO_VER_TUDO });
    expect(lerVerTudo('cursor=c1&titulo=%20')).toEqual({
      cursor: 'c1',
      titulo: TITULO_PADRAO_VER_TUDO,
    });
  });
});

describe('destinoDaSecaoHome', () => {
  it('não oferece destino sem next_cursor', () => {
    expect(destinoDaSecaoHome({ kind: 'featured_albums', title: 'A', nextCursor: null })).toBeNull();
    expect(destinoDaSecaoHome({ kind: 'featured_albums', title: 'A', nextCursor: '' })).toBeNull();
  });

  it('abre a listagem real pelo cursor da seção', () => {
    expect(
      destinoDaSecaoHome({ kind: 'featured_albums', title: 'Álbuns', nextCursor: 'cur-1' }),
    ).toBe(rotaVerTudo('cur-1', 'Álbuns'));
  });

  it('leva a seção de mixes direto para a página de mixes e rádios, sem listagem intermediária', () => {
    expect(destinoDaSecaoHome({ kind: 'mix_list', title: 'Seus mixes', nextCursor: 'cur-2' })).toBe(
      ROTA_MIXES,
    );
    expect(ROTA_MIXES).toBe('#/library/mixes');
  });

  it('nunca aponta para a busca', () => {
    expect(
      destinoDaSecaoHome({ kind: 'generic', title: 'T', nextCursor: 'cur-3' }),
    ).not.toContain('#/search');
  });
});

describe('itemDaListagem', () => {
  it('mapeia o item do contrato para o cartão sem inventar campo', () => {
    expect(
      itemDaListagem({
        type: 'album',
        id: 'a1',
        title: 'Álbum',
        subtitle: 'Artista',
        imageId: 'ab/cd',
        qualityTier: 'lossless',
        artistId: null,
        albumId: null,
        explicit: true,
      }),
    ).toEqual({
      id: 'a1',
      titulo: 'Álbum',
      subtitulo: 'Artista',
      imagemId: 'ab/cd',
      tipo: 'album',
      tier: 'lossless',
      artistaId: null,
      albumId: null,
      explicito: true,
    });
  });

  it('deixa ausente o que o contrato não mandou', () => {
    const item = itemDaListagem({
      type: 'track',
      id: 't1',
      title: 'Faixa',
      subtitle: null,
      imageId: null,
    });

    expect(item.artistaId).toBeNull();
    expect(item.albumId).toBeNull();
    expect(item.tier).toBeNull();
    expect(item.explicito).toBeNull();
  });
});

describe('mesclarListagem', () => {
  const a = { id: 'a', titulo: 'A', tipo: 'album' } as const;
  const b = { id: 'b', titulo: 'B', tipo: 'album' } as const;
  const c = { id: 'c', titulo: 'C', tipo: 'album' } as const;

  it('mantém a ordem recebida e descarta o que já está na lista', () => {
    expect(mesclarListagem([a, b], [b, c]).map((item) => item.id)).toEqual(['a', 'b', 'c']);
  });
});

describe('secaoDoCursor', () => {
  const secoes = [
    { id: 's1', nextCursor: null, items: [1] },
    { id: 's2', nextCursor: 'cur-2', items: [2] },
  ];

  it('acha a seção que gerou o cursor', () => {
    expect(secaoDoCursor(secoes, 'cur-2')?.id).toBe('s2');
  });

  it('não acha nada sem cursor ou com cursor desconhecido', () => {
    expect(secaoDoCursor(secoes, null)).toBeNull();
    expect(secaoDoCursor(secoes, 'outro')).toBeNull();
    expect(secaoDoCursor(undefined, 'cur-2')).toBeNull();
  });
});

describe('destinoDoItem', () => {
  it('abre a faixa no álbum dela com a faixa destacada', () => {
    expect(destinoDoItem({ type: 'track', id: 't1', albumId: 'a9' })).toBe(
      '#/detail/a9?tipo=album&faixa=t1',
    );
  });

  it('abre o detalhe do tipo do item nos demais casos', () => {
    expect(destinoDoItem({ type: 'album', id: 'a1', albumId: null })).toBe('#/detail/a1?tipo=album');
    expect(destinoDoItem({ type: 'artist', id: 'r1' })).toBe('#/detail/r1?tipo=artist');
    expect(destinoDoItem({ type: 'playlist', id: 'p1', albumId: null })).toBe(
      '#/detail/p1?tipo=playlist',
    );
    expect(destinoDoItem({ type: 'track', id: 't2', albumId: null })).toBe('#/detail/t2?tipo=track');
  });
});
