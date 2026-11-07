export class BarraLateral {
  recolhida = $state(false);
  alternar(): void {
    this.recolhida = !this.recolhida;
  }
}
export const barraLateral = new BarraLateral();
