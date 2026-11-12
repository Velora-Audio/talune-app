const ROTA_DE_AUTH = '/auth';
const ROTA_DA_MUSICA = '/';

export function destinoAposLogin(rotaAtual: string): string | null {
  return rotaAtual === ROTA_DE_AUTH ? ROTA_DA_MUSICA : null;
}

export function irAposLogin(rotaAtual: string, ir: (rota: string) => void): void {
  const destino = destinoAposLogin(rotaAtual);
  if (destino !== null) ir(destino);
}
