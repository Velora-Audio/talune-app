const ROTA_DA_MUSICA = '/';

export function destinoAposLogin(): string {
  return ROTA_DA_MUSICA;
}

export function irAposLogin(ir: (rota: string) => void): void {
  ir(destinoAposLogin());
}
