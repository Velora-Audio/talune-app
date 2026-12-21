export interface ItemConfiguracao {
  id: string;
  titulo: string;
  descricao: string;
  secao: string;
  palavras?: readonly string[];
}

export function normalizarConfiguracao(texto: string): string {
  return texto
    .normalize('NFD')
    .replace(/\p{Diacritic}/gu, '')
    .toLowerCase()
    .replace(/[-_./]+/g, ' ')
    .replace(/\s+/g, ' ')
    .trim();
}

export function itemCombina(item: ItemConfiguracao, termo: string): boolean {
  const alvo = normalizarConfiguracao(termo);
  if (alvo === '') return true;
  const campos = [item.id, item.titulo, item.descricao, item.secao, ...(item.palavras ?? [])];
  return campos.some((campo) => normalizarConfiguracao(campo).includes(alvo));
}

export function filtrarItens(
  itens: readonly ItemConfiguracao[],
  termo: string,
): ItemConfiguracao[] {
  if (normalizarConfiguracao(termo) === '') return [...itens];
  return itens.filter((item) => itemCombina(item, termo));
}

export function idsVisiveis(itens: readonly ItemConfiguracao[], termo: string): Set<string> {
  return new Set(filtrarItens(itens, termo).map((item) => item.id));
}

export function secaoTemItemVisivel(
  itensDaSecao: readonly string[],
  visiveis: ReadonlySet<string>,
): boolean {
  return itensDaSecao.some((id) => visiveis.has(id));
}

export function contarItensVisiveis(
  itensDaSecao: readonly string[],
  visiveis: ReadonlySet<string>,
): number {
  return itensDaSecao.filter((id) => visiveis.has(id)).length;
}
