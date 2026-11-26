export function focoDentroDoPainel(raiz: Element | null, ativo: Element | null): boolean {
  return raiz !== null && ativo !== null && raiz.contains(ativo);
}
