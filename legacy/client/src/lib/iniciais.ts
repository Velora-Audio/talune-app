function inicialDaPalavra(palavra: string): string {
  const [primeira] = Array.from(palavra.replace(/^[^\p{L}\p{N}]+/u, ''));
  return primeira ?? '';
}

export function iniciaisDe(nome: string | null | undefined): string {
  const letras = (nome ?? '')
    .trim()
    .split(/\s+/)
    .map(inicialDaPalavra)
    .filter((letra) => letra !== '');
  const escolhidas = letras.length > 1 ? [letras[0], letras.at(-1)] : letras.slice(0, 1);
  return escolhidas.join('').toLocaleUpperCase('pt-BR');
}
