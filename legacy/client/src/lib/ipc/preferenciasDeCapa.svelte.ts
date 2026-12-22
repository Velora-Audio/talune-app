import { coverAnimatedGet, coverAnimatedSet } from './commands';
import { descreverErroDePreferencia } from './capasAnimadas';

const CONSULTA_SEM_MOVIMENTO_REDUZIDO = '(prefers-reduced-motion: no-preference)';

class PreferenciasDeCapa {
  animadas = $state<boolean | null>(null);
  movimentoLivre = $state(false);
  erro = $state<string | null>(null);
  #leitura: Promise<void> | null = null;

  carregar(): Promise<void> {
    this.#leitura ??= this.#ler();
    return this.#leitura;
  }

  async #ler(): Promise<void> {
    try {
      const salva = await coverAnimatedGet();
      this.animadas = salva.animated;
    } catch {
      this.#leitura = null;
    }
  }

  observarMovimento(): () => void {
    if (typeof matchMedia !== 'function') return () => {};
    const consulta = matchMedia(CONSULTA_SEM_MOVIMENTO_REDUZIDO);
    const aplicar = () => {
      this.movimentoLivre = consulta.matches;
    };
    aplicar();
    consulta.addEventListener('change', aplicar);
    return () => consulta.removeEventListener('change', aplicar);
  }

  async definirAnimadas(ligada: boolean): Promise<boolean> {
    this.erro = null;
    try {
      const salva = await coverAnimatedSet(ligada);
      this.animadas = salva.animated;
      return true;
    } catch (erro) {
      this.erro = descreverErroDePreferencia(erro);
      return false;
    }
  }
}

export const preferenciasDeCapa = new PreferenciasDeCapa();
