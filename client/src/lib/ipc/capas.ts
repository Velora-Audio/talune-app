import { convertFileSrc } from '@tauri-apps/api/core';
import type { CatalogImageTemplate } from './types';

export const ESQUEMA_DE_CAPAS = 'talune-cover';

function urlLocal(caminho: string): string {
  try {
    return convertFileSrc(caminho, ESQUEMA_DE_CAPAS);
  } catch {
    return `${ESQUEMA_DE_CAPAS}://localhost/${encodeURIComponent(caminho)}`;
  }
}

function idLimpo(id: string | null | undefined): string | null {
  const limpo = id?.trim() ?? '';
  if (limpo.length === 0 || limpo.includes('://')) {
    return null;
  }
  return limpo;
}

export function urlDaCapa(
  template: CatalogImageTemplate | null,
  imagemId: string | null,
  tamanho: number,
): string | null {
  const id = idLimpo(imagemId);
  if (!template || id === null) {
    return null;
  }

  const tamanhos = [...template.sizes].sort((a, b) => a - b);
  const escolhido = tamanhos.find((disponivel) => disponivel >= tamanho) ?? tamanhos.at(-1);
  if (escolhido === undefined) {
    return null;
  }

  return urlLocal(`image/${escolhido}/${id}`);
}

export function urlDoVideoDaCapa(videoCoverId: string | null | undefined): string | null {
  const id = idLimpo(videoCoverId);
  return id === null ? null : urlLocal(`video/${id}`);
}
