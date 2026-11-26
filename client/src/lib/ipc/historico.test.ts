import { describe, expect, it } from 'vitest';
import { agruparHistorico, diaLocal, MINIMO_EXECUCOES_POR_ALBUM } from './historico';
import type { LibraryHistoryEntry } from './types';

function em(ano: number, mes: number, dia: number, hora = 12, minuto = 0): number {
  return new Date(ano, mes - 1, dia, hora, minuto).getTime();
}

function execucao(playId: number, sobras: Partial<LibraryHistoryEntry> = {}): LibraryHistoryEntry {
  return {
    playId,
    trackId: String(1000 + playId),
    title: `Faixa ${playId}`,
    artist: 'Íris Cobalto',
    album: null,
    albumId: null,
    imageId: null,
    durationMs: 200_000,
    playedAt: em(2026, 11, 9, 20, 60 - playId),
    ...sobras,
  };
}

describe('diaLocal', () => {
  it('usa a data no fuso local, com mês e dia de dois dígitos', () => {
    expect(diaLocal(em(2026, 1, 5, 0, 1))).toBe('2026-01-05');
    expect(diaLocal(em(2026, 12, 31, 23, 59))).toBe('2026-12-31');
  });
});

describe('agruparHistorico', () => {
  it('sem execuções não devolve dias', () => {
    expect(agruparHistorico([])).toEqual([]);
  });

  it('agrupa por dia na ordem do core, sem reordenar', () => {
    const dias = agruparHistorico([
      execucao(5, { playedAt: em(2026, 11, 9, 21) }),
      execucao(4, { playedAt: em(2026, 11, 9, 10) }),
      execucao(3, { playedAt: em(2026, 11, 8, 22) }),
    ]);

    expect(dias.map((dia) => dia.dia)).toEqual(['2026-11-09', '2026-11-08']);
    expect(dias[0]?.blocos).toHaveLength(2);
    expect(dias[1]?.blocos).toHaveLength(1);
    expect(
      dias[0]?.blocos.map((bloco) => (bloco.tipo === 'linha' ? bloco.entrada.playId : -1)),
    ).toEqual([5, 4]);
  });

  it('faixas soltas, sem albumId, viram linhas simples', () => {
    const dias = agruparHistorico([execucao(3), execucao(2), execucao(1)]);

    expect(dias[0]?.blocos.every((bloco) => bloco.tipo === 'linha')).toBe(true);
  });

  it('execuções seguidas do mesmo álbum viram um bloco com as faixas daquelas execuções', () => {
    const dias = agruparHistorico([
      execucao(3, { albumId: 'a1', album: 'Maré de Vidro', imageId: 'alb/1' }),
      execucao(2, { albumId: 'a1', album: 'Maré de Vidro', imageId: 'alb/1' }),
      execucao(1, { albumId: 'a1', album: 'Maré de Vidro', imageId: 'alb/1' }),
    ]);

    expect(dias[0]?.blocos).toHaveLength(1);
    const bloco = dias[0]?.blocos[0];
    expect(bloco?.tipo).toBe('album');
    if (bloco?.tipo !== 'album') return;
    expect(bloco.albumId).toBe('a1');
    expect(bloco.album).toBe('Maré de Vidro');
    expect(bloco.imageId).toBe('alb/1');
    expect(bloco.entradas.map((entrada) => entrada.playId)).toEqual([3, 2, 1]);
  });

  it('uma única execução de um álbum continua linha simples', () => {
    expect(MINIMO_EXECUCOES_POR_ALBUM).toBe(2);
    const dias = agruparHistorico([execucao(1, { albumId: 'a1', album: 'Maré de Vidro' })]);

    expect(dias[0]?.blocos[0]?.tipo).toBe('linha');
  });

  it('o álbum só agrupa execuções vizinhas: outra faixa no meio quebra o bloco', () => {
    const dias = agruparHistorico([
      execucao(4, { albumId: 'a1' }),
      execucao(3, { albumId: 'a1' }),
      execucao(2, { albumId: 'b2' }),
      execucao(1, { albumId: 'a1' }),
    ]);

    expect(dias[0]?.blocos.map((bloco) => bloco.tipo)).toEqual(['album', 'linha', 'linha']);
  });

  it('o bloco não atravessa a virada do dia', () => {
    const dias = agruparHistorico([
      execucao(2, { albumId: 'a1', playedAt: em(2026, 11, 9, 0, 5) }),
      execucao(1, { albumId: 'a1', playedAt: em(2026, 11, 8, 23, 55) }),
    ]);

    expect(dias).toHaveLength(2);
    expect(dias.every((dia) => dia.blocos.every((bloco) => bloco.tipo === 'linha'))).toBe(true);
  });

  it('albumId em branco conta como ausente', () => {
    const dias = agruparHistorico([execucao(2, { albumId: '  ' }), execucao(1, { albumId: '  ' })]);

    expect(dias[0]?.blocos.map((bloco) => bloco.tipo)).toEqual(['linha', 'linha']);
  });

  it('título e capa do cabeçalho vêm da primeira execução que os traz, nunca inventados', () => {
    const dias = agruparHistorico([
      execucao(2, { albumId: 'a1', album: null, imageId: null }),
      execucao(1, { albumId: 'a1', album: 'Maré de Vidro', imageId: 'alb/1' }),
    ]);
    const bloco = dias[0]?.blocos[0];

    expect(bloco?.tipo === 'album' && bloco.album).toBe('Maré de Vidro');
    expect(bloco?.tipo === 'album' && bloco.imageId).toBe('alb/1');

    const vazio = agruparHistorico([execucao(2, { albumId: 'a1' }), execucao(1, { albumId: 'a1' })]);
    const semDados = vazio[0]?.blocos[0];
    expect(semDados?.tipo === 'album' && semDados.album).toBeNull();
    expect(semDados?.tipo === 'album' && semDados.imageId).toBeNull();
  });

  it('reagrupar a lista acumulada junta o bloco que uma página cortou ao meio', () => {
    const primeira = [
      execucao(4, { albumId: 'a1' }),
      execucao(3, { albumId: 'a1' }),
    ];
    const segunda = [execucao(2, { albumId: 'a1' }), execucao(1)];

    const cortada = agruparHistorico(primeira);
    const inteira = agruparHistorico([...primeira, ...segunda]);

    expect(cortada[0]?.blocos[0]).toMatchObject({ tipo: 'album' });
    const bloco = inteira[0]?.blocos[0];
    expect(bloco?.tipo === 'album' && bloco.entradas).toHaveLength(3);
    expect(inteira[0]?.blocos[1]?.tipo).toBe('linha');
  });
});
