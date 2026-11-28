export const TITULO_INDISPONIVEL = 'Título indisponível';

export function rotuloDeTitulo(id: string, title: string): string {
  const limpo = title.trim();
  if (limpo.length === 0) return TITULO_INDISPONIVEL;
  if (limpo === id.trim()) return TITULO_INDISPONIVEL;
  return title;
}
