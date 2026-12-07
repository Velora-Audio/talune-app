// Tamanho do cache em unidades legíveis: B, KB, MB, GB e TB com no máximo
// uma casa decimal, no idioma da interface.
const UNIDADES = ['B', 'KB', 'MB', 'GB', 'TB'] as const;

export function formatarBytes(bytes: number, localidade = 'pt-BR'): string {
  const total = Number.isFinite(bytes) && bytes > 0 ? bytes : 0;
  if (total < 1024) return `${total} ${UNIDADES[0]}`;

  let valor = total;
  let unidade = 0;
  while (valor >= 1024 && unidade < UNIDADES.length - 1) {
    valor /= 1024;
    unidade += 1;
  }
  const texto = new Intl.NumberFormat(localidade, { maximumFractionDigits: 1 }).format(valor);
  return `${texto} ${UNIDADES[unidade]}`;
}
