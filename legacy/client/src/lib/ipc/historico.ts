import type { LibraryHistoryEntry } from './types';

export const MINIMO_EXECUCOES_POR_ALBUM = 2;

export type BlocoHistorico =
  | { tipo: 'linha'; entrada: LibraryHistoryEntry }
  | {
      tipo: 'album';
      albumId: string;
      album: string | null;
      imageId: string | null;
      entradas: LibraryHistoryEntry[];
    };

export interface DiaHistorico {
  dia: string;
  blocos: BlocoHistorico[];
}

export function diaLocal(instanteMs: number): string {
  const data = new Date(instanteMs);
  const mes = String(data.getMonth() + 1).padStart(2, '0');
  const dia = String(data.getDate()).padStart(2, '0');
  return `${data.getFullYear()}-${mes}-${dia}`;
}

function albumDaEntrada(entrada: LibraryHistoryEntry): string | null {
  const id = entrada.albumId?.trim() ?? '';
  return id === '' ? null : id;
}

function porDia(entradas: readonly LibraryHistoryEntry[]): Array<[string, LibraryHistoryEntry[]]> {
  const dias: Array<[string, LibraryHistoryEntry[]]> = [];
  for (const entrada of entradas) {
    const dia = diaLocal(entrada.playedAt);
    const ultimo = dias.at(-1);
    if (ultimo !== undefined && ultimo[0] === dia) ultimo[1].push(entrada);
    else dias.push([dia, [entrada]]);
  }
  return dias;
}

function corridasDeAlbum(entradas: readonly LibraryHistoryEntry[]): LibraryHistoryEntry[][] {
  const corridas: LibraryHistoryEntry[][] = [];
  for (const entrada of entradas) {
    const ultima = corridas.at(-1);
    const album = albumDaEntrada(entrada);
    const primeira = ultima?.[0];
    if (ultima !== undefined && primeira !== undefined && album !== null && albumDaEntrada(primeira) === album) {
      ultima.push(entrada);
    } else {
      corridas.push([entrada]);
    }
  }
  return corridas;
}

function blocosDaCorrida(corrida: LibraryHistoryEntry[]): BlocoHistorico[] {
  const albumId = albumDaEntrada(corrida[0]!);
  if (albumId === null || corrida.length < MINIMO_EXECUCOES_POR_ALBUM) {
    return corrida.map((entrada) => ({ tipo: 'linha', entrada }));
  }
  return [
    {
      tipo: 'album',
      albumId,
      album: corrida.find((entrada) => entrada.album)?.album ?? null,
      imageId: corrida.find((entrada) => entrada.imageId)?.imageId ?? null,
      entradas: corrida,
    },
  ];
}

export function agruparHistorico(entradas: readonly LibraryHistoryEntry[]): DiaHistorico[] {
  return porDia(entradas).map(([dia, doDia]) => ({
    dia,
    blocos: corridasDeAlbum(doDia).flatMap(blocosDaCorrida),
  }));
}
