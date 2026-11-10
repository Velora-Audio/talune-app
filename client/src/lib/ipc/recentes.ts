import type { ItemTrilho } from '../../components/comum/Trilho.svelte';
import type { LibraryRecentDay } from './types';

const TIPOS_TOCAVEIS = ['album', 'artist', 'playlist', 'track'] as const;

type TipoTocavel = (typeof TIPOS_TOCAVEIS)[number];

function tipoTocavel(tipo: string | null): tipo is TipoTocavel {
  return TIPOS_TOCAVEIS.some((aceito) => aceito === tipo);
}

export function itemDoUltimoOuvido(dias: readonly LibraryRecentDay[]): ItemTrilho | null {
  for (const dia of dias) {
    for (const entrada of dia.entries) {
      if (!entrada.itemId || !tipoTocavel(entrada.itemType)) continue;
      return {
        id: entrada.itemId,
        titulo: entrada.title,
        subtitulo: entrada.subtitle,
        imagemId: entrada.imageId,
        tipo: entrada.itemType,
      };
    }
  }
  return null;
}
