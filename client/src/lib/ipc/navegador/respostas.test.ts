import { describe, expect, it, vi } from 'vitest';
import { agruparHistorico } from '../historico';
import { itemDoUltimoOuvido } from '../recentes';
import type {
  AuthChallenge,
  CatalogAlbumCredits,
  CatalogDetailPage,
  CatalogHomePage,
  CatalogSuggestion,
  CollectionFeedPage,
  LibraryHistoryPage,
  LibraryPage,
  LibraryRecentAlbumsPage,
  LibraryRecentDay,
  QueueStatus,
  QueueView,
  TrackRef,
} from '../types';
import { responderComando } from './respostas';

function capturar(acao: () => unknown): unknown {
  try {
    acao();
  } catch (erro) {
    return erro;
  }
  return null;
}

describe('respostas simuladas do modo navegador', () => {
  it('recusa comando desconhecido no formato do shell', () => {
    const erro = capturar(() => responderComando('comando_inexistente'));

    expect(erro).toMatchObject({
      code: 'comando_desconhecido',
      retryable: false,
    });
    expect(typeof (erro as { message?: unknown }).message).toBe('string');
  });

  it('devolve dias de recentes no formato de LibraryRecentDay', () => {
    const dias = responderComando('library_recents', {
      dayLimit: 1,
      entryLimit: 10,
    }) as LibraryRecentDay[];

    expect(dias.length).toBeGreaterThan(0);

    for (const dia of dias) {
      expect(dia.date).toMatch(/^\d{4}-\d{2}-\d{2}$/);
      expect(dia.entries.length).toBeGreaterThan(0);

      for (const entrada of dia.entries) {
        expect(typeof entrada.kind).toBe('string');
        expect(typeof entrada.title).toBe('string');
        expect(typeof entrada.playCount).toBe('number');
        expect(typeof entrada.lastPlayedAt).toBe('number');
      }
    }

    expect(itemDoUltimoOuvido(dias)).not.toBeNull();
  });

  it('devolve histórico por execução, mais novo primeiro e com cursor opaco', () => {
    const pagina = responderComando('library_history', { limit: 1 }) as LibraryHistoryPage;

    expect(pagina.items).toHaveLength(1);
    expect(pagina.items[0]?.playId).not.toBe(pagina.items[0]?.trackId);
    expect(pagina.nextCursor).toBe('navegador:1');

    const anterior = responderComando('library_history', {
      limit: 1,
      cursor: pagina.nextCursor,
    }) as LibraryHistoryPage;
    expect(anterior.items[0]?.playId).toBeLessThan(pagina.items[0]?.playId ?? 0);
  });

  it('o histórico simulado cobre álbum, faixa solta e dois dias, e acaba sem cursor', () => {
    const entradas: LibraryHistoryPage['items'] = [];
    let cursor: string | null = null;
    do {
      const pagina = responderComando('library_history', {
        limit: 2,
        cursor,
      }) as LibraryHistoryPage;
      entradas.push(...pagina.items);
      cursor = pagina.nextCursor ?? null;
    } while (cursor !== null);

    const dias = agruparHistorico(entradas);
    const tipos = dias.flatMap((dia) => dia.blocos.map((bloco) => bloco.tipo));

    expect(new Set(entradas.map((entrada) => entrada.playId)).size).toBe(entradas.length);
    expect(dias.length).toBeGreaterThanOrEqual(2);
    expect(tipos).toContain('album');
    expect(tipos).toContain('linha');
  });

  it('devolve um álbum salvo e um álbum só com duas faixas curtidas', () => {
    const pagina = responderComando('library_recent_albums', {
      limit: 50,
      offset: 0,
    }) as LibraryRecentAlbumsPage;

    expect(pagina.items).toHaveLength(2);
    expect(pagina.items[0]?.albumSaved).toBe(false);
    expect(pagina.items[0]?.tracks).toHaveLength(2);
    expect(pagina.items[0]?.tracks?.every((faixa) => faixa.type === 'track')).toBe(true);
    expect(pagina.items[1]?.albumSaved).toBe(true);
    expect(pagina.items[1]?.tracks).toBeUndefined();
    expect(pagina.total).toBe(2);
  });

  it('devolve página de catalog_home que a Home consome', () => {
    const pagina = responderComando('catalog_home', {
      feed: 'for_you',
      limit: 20,
    }) as CatalogHomePage;

    expect(pagina.audience).toBe('user');
    expect(pagina.images?.sizes.length).toBeGreaterThan(0);
    expect(pagina.sections.length).toBeGreaterThan(0);

    const titulos = pagina.sections.map((secao) => secao.title);
    expect(titulos).toContain('Álbuns em destaque');

    const itens = pagina.sections.flatMap((secao) => secao.items);
    expect(itens.length).toBeGreaterThan(0);

    for (const item of itens) {
      expect(['artist', 'album', 'playlist', 'track']).toContain(item.type);
      expect(item.id.length).toBeGreaterThan(0);
      expect(item.title.length).toBeGreaterThan(0);
    }

    const album = pagina.sections
      .flatMap((secao) => secao.items)
      .find((item) => item.type === 'album');
    expect(album?.artistId).toBeTruthy();
  });

  it('devolve página de catalog_explore com novidades, principais e vídeos', () => {
    const pagina = responderComando('catalog_explore', {
      limit: 20,
      country: 'BR',
      locale: 'pt-BR',
    }) as CatalogHomePage;

    expect(pagina.sections.map((secao) => secao.kind)).toEqual([
      'new_releases',
      'top_hits',
      'videos',
    ]);
    expect(pagina.images?.sizes.length).toBeGreaterThan(0);

    const video = pagina.sections
      .find((secao) => secao.kind === 'videos')
      ?.items.find((item) => item.type === 'video');

    expect(video?.imageId).toBeNull();
    expect(video?.subtitle).toBeTruthy();
  });

  it('pagina a biblioteca com itens completos', () => {
    const pagina = responderComando('library_query', {
      kind: 'albums',
      limit: 1,
      offset: 1,
      sort: 'added',
    }) as LibraryPage;

    expect(pagina.total).toBeGreaterThan(1);
    expect(pagina.items).toHaveLength(1);

    const [item] = pagina.items;
    expect(item?.type).toBe('album');
    expect(item?.id.length).toBeGreaterThan(0);
    expect(item?.title.length).toBeGreaterThan(0);
  });

  it('devolve estado de fila plausível', () => {
    const status = responderComando('queue_status') as QueueStatus;

    expect(status.trackId.length).toBeGreaterThan(0);
    expect(status.durationMs).toBeGreaterThan(0);
    expect(typeof status.isPlaying).toBe('boolean');

    const faixa = responderComando('queue_track', { trackId: status.trackId }) as TrackRef;
    expect(faixa.trackId).toBe(status.trackId);
    expect(faixa.images?.sizes.length).toBeGreaterThan(0);
  });

  it('queue_set devolve a ordem pedida e só reinicia quando a faixa atual muda', () => {
    const original = responderComando('queue_get') as QueueView;
    const [a, b, c, d, e] = original.trackIds;
    const ordem = [a, b, d, c, e] as string[];
    responderComando('queue_play_list', { trackIds: original.trackIds, index: 1, source: null });
    responderComando('player_seek', { seconds: 42 });

    const mantida = responderComando('queue_set', {
      trackIds: ordem,
      index: 1,
      source: null,
    }) as QueueStatus;
    const vista = responderComando('queue_get') as QueueView;

    expect(vista.trackIds).toEqual(ordem);
    expect(vista.index).toBe(1);
    expect(mantida.trackId).toBe(b);
    expect(mantida.positionMs).toBe(42_000);

    const trocada = responderComando('queue_set', {
      trackIds: ordem,
      index: 2,
      source: null,
    }) as QueueStatus;

    expect(trocada.trackId).toBe(d);
    expect(trocada.positionMs).toBe(0);

    responderComando('queue_set', {
      trackIds: original.trackIds,
      index: original.index,
      source: null,
    });
    responderComando('queue_pause');
  });

  it('devolve mixes no formato do contrato com paginacao por cursor', () => {
    const primeira = responderComando('collection_mixes', { limit: 20 }) as CatalogDetailPage;

    expect(primeira.sections).toHaveLength(1);
    expect(primeira.sections[0]?.kind).toBe('mix_list');
    expect(primeira.sections[0]?.items[0]?.type).toBe('playlist');
    expect(primeira.sections[0]?.items[0]?.imageId).toMatch(/^t:[0-9a-f]{32}$/);
    expect(primeira.sections[0]?.nextCursor).toBe('cur-mixes-2');

    const segunda = responderComando('collection_mixes', {
      cursor: primeira.sections[0]?.nextCursor,
    }) as CatalogDetailPage;

    expect(segunda.sections[0]?.items[0]?.id).not.toBe(
      primeira.sections[0]?.items[0]?.id,
    );
    expect(segunda.sections[0]?.nextCursor).toBeNull();
  });

  it('devolve créditos do álbum com resenha e papéis', () => {
    const creditos = responderComando('catalog_album_credits', {
      id: 'fake-alb-01',
    }) as CatalogAlbumCredits;

    expect(creditos.review?.source).toBe('TiVo');
    expect(creditos.review?.text.length).toBeGreaterThan(0);
    expect(creditos.roles.length).toBeGreaterThan(0);
    expect(creditos.roles[0]?.contributors.length).toBeGreaterThan(0);
    expect(creditos.roles[0]?.contributors[0]?.name.length).toBeGreaterThan(0);
  });

  it('a página simulada do artista traz bio', () => {
    const pagina = responderComando('catalog_artist', { id: 'fake-art-01' }) as CatalogDetailPage;

    expect(pagina.item?.type).toBe('artist');
    expect(pagina.item?.description?.length).toBeGreaterThan(0);
  });

  it('devolve feed no formato do contrato com selo de nao visto', () => {
    const feed = responderComando('collection_feed', { limit: 50 }) as CollectionFeedPage;

    expect(feed.entries.length).toBeGreaterThan(0);
    expect(feed.entries[0]?.occurredAt).toMatch(/^\d{4}-\d{2}-\d{2}$/);
    expect(feed.entries.some((entrada) => !entrada.seen)).toBe(true);
    expect(feed.unseenTotal).toBe(feed.entries.filter((entrada) => !entrada.seen).length);
    expect(feed.entries[0]?.item.type).toBe('album');
  });

  it('auth_login com device devolve desafio coerente com código e endereço completo', () => {
    const device = responderComando('auth_login', { flow: 'device' }) as AuthChallenge;

    expect(device.flow).toBe('device');
    expect(device.loginId.length).toBeGreaterThan(0);
    expect(device.userCode.trim().length).toBeGreaterThan(0);
    expect(device.verificationUri).toMatch(/^https:\/\//);
    expect(device.verificationUriComplete).toMatch(/^https:\/\//);
    expect(device.verificationUriComplete).toContain(device.userCode);
    expect(device.expiresIn).toBeGreaterThan(0);
    expect(device.interval).toBeGreaterThan(0);
  });

  it('auth_login sem device mantém o desafio external do navegador', () => {
    const external = responderComando('auth_login', { flow: 'external' }) as AuthChallenge;
    const padrao = responderComando('auth_login', {}) as AuthChallenge;

    expect(external.flow).toBe('external');
    expect(padrao.flow).toBe('external');
  });

  it('suggest filtra pelo termo e respeita o limite', () => {
    const todas = responderComando('catalog_suggest', { query: '', limit: 10 }) as CatalogSuggestion[];
    expect(todas.length).toBeGreaterThan(0);

    const filtradas = responderComando('catalog_suggest', {
      query: 'maré',
      limit: 10,
    }) as CatalogSuggestion[];
    expect(filtradas.length).toBeGreaterThan(0);
    for (const item of filtradas) {
      expect(`${item.title} ${item.subtitle}`.toLowerCase()).toContain('maré');
      expect(['track', 'album', 'artist', 'playlist']).toContain(item.kind);
    }

    const uma = responderComando('catalog_suggest', { query: '', limit: 1 }) as CatalogSuggestion[];
    expect(uma).toHaveLength(1);
  });

  it('downloads lista os baixados e remove por track_id', async () => {
    vi.resetModules();
    const fresco = (await import('./respostas')) as typeof import('./respostas');

    const lista = fresco.responderComando('downloads_list') as LibraryPage;
    expect(lista.total).toBe(lista.items.length);
    expect(lista.items.length).toBeGreaterThan(0);
    const [primeiro] = lista.items;
    expect(primeiro?.type).toBe('track');

    const removido = fresco.responderComando('downloads_remove', {
      trackId: Number(primeiro?.id),
    }) as { trackId: number; removed: boolean };
    expect(removido.removed).toBe(true);

    const depois = fresco.responderComando('downloads_list') as LibraryPage;
    expect(depois.items.map((item) => item.id)).not.toContain(primeiro?.id);

    const ausente = fresco.responderComando('downloads_remove', {
      trackId: 999_999_999,
    }) as { trackId: number; removed: boolean };
    expect(ausente.removed).toBe(false);
  });

  it('cache_tamanho devolve bytes e arquivos sem apagar nada', () => {
    const tamanho = responderComando('cache_tamanho') as { bytes: number; arquivos: number };

    expect(tamanho.bytes).toBeGreaterThan(0);
    expect(tamanho.arquivos).toBeGreaterThan(0);
  });

  it('queue_play_list reinicia a faixa mesmo quando o índice é o mesmo', () => {
    const original = responderComando('queue_get') as QueueView;
    responderComando('queue_play_list', { trackIds: original.trackIds, index: 1, source: null });
    responderComando('player_seek', { seconds: 30 });

    const status = responderComando('queue_play_list', {
      trackIds: original.trackIds,
      index: 1,
      source: null,
    }) as QueueStatus;

    expect(status.positionMs).toBe(0);

    responderComando('queue_set', {
      trackIds: original.trackIds,
      index: original.index,
      source: null,
    });
    responderComando('queue_pause');
  });

  it('player_crossfade_set prende em 12 s e get devolve o valor', () => {
    const antes = responderComando('player_crossfade_get') as { ms: number };
    expect(antes.ms).toBe(0);

    const status = responderComando('player_crossfade_set', { ms: 2000 }) as QueueStatus;
    expect(typeof status.positionMs).toBe('number');

    const lido = responderComando('player_crossfade_get') as { ms: number };
    expect(lido.ms).toBe(2000);

    responderComando('player_crossfade_set', { ms: 99_999 });
    const preso = responderComando('player_crossfade_get') as { ms: number };
    expect(preso.ms).toBe(12_000);

    responderComando('player_crossfade_set', { ms: 0 });
  });

  it('explicit_allow alterna e persiste no modo navegador', () => {
    const antes = responderComando('explicit_allow_get') as { allowed: boolean };
    expect(antes.allowed).toBe(true);

    const desligado = responderComando('explicit_allow_set', { allowed: false }) as {
      allowed: boolean;
    };
    expect(desligado.allowed).toBe(false);

    const lido = responderComando('explicit_allow_get') as { allowed: boolean };
    expect(lido.allowed).toBe(false);

    responderComando('explicit_allow_set', { allowed: true });
  });

  it('fila rica simulada avança, restaura e bloqueia sem erro', () => {
    const pulado = responderComando('queue_skip_occurrence') as QueueStatus;
    expect(typeof pulado.positionMs).toBe('number');

    const restaurado = responderComando('queue_restore') as QueueStatus;
    expect(typeof restaurado.positionMs).toBe('number');

    const bloqueado = responderComando('queue_block_artist', {
      artistId: '42',
      artistName: 'X',
    }) as QueueStatus;
    expect(typeof bloqueado.positionMs).toBe('number');

    const desbloqueado = responderComando('queue_unblock_artist', {
      artistId: '42',
    }) as QueueStatus;
    expect(typeof desbloqueado.positionMs).toBe('number');
  });
});
