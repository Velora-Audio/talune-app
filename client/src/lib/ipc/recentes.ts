import type { ItemTrilho } from '../../components/comum/Trilho.svelte';
import type { LibraryRecentDay } from './types';

const TIPOS_TOCAVEIS = ['album', 'artist', 'playlist', 'track'] as const;

type TipoTocavel = (typeof TIPOS_TOCAVEIS)[number];

function tipoTocavel(tipo: string | null): tipo is TipoTocavel {
  return TIPOS_TOCAVEIS.some((aceito) => aceito === tipo);
}

const TIPOS_ROTEAVEIS = ['album', 'artist', 'playlist'] as const;

export const LIMITE_TOCADOS_NA_BARRA = 5;

export const ROTA_HISTORICO_COMPLETO = '/library/historico';

export interface ItemRecente {
  id: string;
  itemId: string;
  tipo: (typeof TIPOS_ROTEAVEIS)[number];
  rotulo: string;
  subtipo: string | null;
  rota: string;
  imageId: string | null;
}

export function itensTocadosRecentemente(
  dias: readonly LibraryRecentDay[],
  limite = LIMITE_TOCADOS_NA_BARRA,
): ItemRecente[] {
  const vistos = new Set<string>();
  const itens: ItemRecente[] = [];
  for (const dia of dias) {
    for (const entrada of dia.entries) {
      const tipo = TIPOS_ROTEAVEIS.find((aceito) => aceito === entrada.itemType);
      if (tipo === undefined || !entrada.itemId) continue;
      const chave = `${tipo}:${entrada.itemId}`;
      if (vistos.has(chave)) continue;
      vistos.add(chave);
      itens.push({
        id: chave,
        itemId: entrada.itemId,
        tipo,
        rotulo: entrada.title,
        subtipo: entrada.subtitle?.trim() ? entrada.subtitle : null,
        rota: `/detail/${encodeURIComponent(entrada.itemId)}?tipo=${tipo}`,
        imageId: entrada.imageId,
      });
      if (itens.length >= limite) return itens;
    }
  }
  return itens;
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
