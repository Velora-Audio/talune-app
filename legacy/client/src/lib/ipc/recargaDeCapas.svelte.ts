class RecargaDeCapas {
  geracao = $state(0);
  #disponivel = true;

  pedir(): void {
    if (!this.#disponivel) return;
    this.#disponivel = false;
    this.geracao += 1;
  }

  rearmar(): void {
    this.#disponivel = true;
  }
}

export const recargaDeCapas = new RecargaDeCapas();
