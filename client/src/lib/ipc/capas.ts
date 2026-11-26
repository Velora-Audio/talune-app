import { convertFileSrc } from '@tauri-apps/api/core';
import type { CatalogImageTemplate } from './types';

export const ESQUEMA_DE_CAPAS = 'talune-cover';

export const MOLDE_DE_CAPA_LOCAL: CatalogImageTemplate = {
  url: '',
  sizes: [80, 160, 320, 480, 640, 750, 1080, 1280],
};

function urlLocal(caminho: string): string {
  try {
    return convertFileSrc(caminho, ESQUEMA_DE_CAPAS);
  } catch {
    return `${ESQUEMA_DE_CAPAS}://localhost/${encodeURIComponent(caminho)}`;
  }
}

function idDoEsquema(id: string | null | undefined): string | null {
  const limpo = id?.trim() ?? '';
  if (limpo.length === 0 || limpo.includes('://')) {
    return null;
  }
  return limpo.replace(/-/g, '/');
}

export function urlDaCapa(
  template: CatalogImageTemplate | null,
  imagemId: string | null,
  tamanho: number,
): string | null {
  const id = idDoEsquema(imagemId);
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
  const id = idDoEsquema(videoCoverId);
  return id === null ? null : urlLocal(`video/${id}`);
}
