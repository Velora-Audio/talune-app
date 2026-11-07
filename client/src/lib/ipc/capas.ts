import type { CatalogImageTemplate } from './types';

const MARCADOR_ID = '{id}';
const MARCADOR_TAMANHO = '{size}';

export function urlDaCapa(
  template: CatalogImageTemplate | null,
  imagemId: string | null,
  tamanho: number,
): string | null {
  if (!template || !template.url.includes(MARCADOR_ID)) {
    return null;
  }

  const id = imagemId?.trim() ?? '';
  if (id.length === 0 || id.includes('://')) {
    return null;
  }

  const comId = template.url.split(MARCADOR_ID).join(id);
  if (!template.url.includes(MARCADOR_TAMANHO)) {
    return comId;
  }

  const tamanhos = [...template.sizes].sort((a, b) => a - b);
  const escolhido = tamanhos.find((disponivel) => disponivel >= tamanho) ?? tamanhos.at(-1);
  if (escolhido === undefined) {
    return null;
  }

  return comId.split(MARCADOR_TAMANHO).join(String(escolhido));
}
