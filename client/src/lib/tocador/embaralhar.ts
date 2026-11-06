export function embaralharOrdem<T>(itens: readonly T[], sorteio: () => number = Math.random): T[] {
  const ordem = [...itens];
  for (let i = ordem.length - 1; i > 0; i -= 1) {
    const j = Math.floor(sorteio() * (i + 1));
    const atual = ordem[i] as T;
    ordem[i] = ordem[j] as T;
    ordem[j] = atual;
  }
  return ordem;
}
