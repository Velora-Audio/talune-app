import { coverAnimatedGet, coverAnimatedSet, coverQualityGet, coverQualitySet } from './commands';
import { descreverErroDePreferencia } from './capasAnimadas';
import type { CoverQualityId } from './types';

const CONSULTA_SEM_MOVIMENTO_REDUZIDO = '(prefers-reduced-motion: no-preference)';

class PreferenciasDeCapa {
  qualidade = $state<CoverQualityId | null>(null);
  animadas = $state<boolean | null>(null);
  movimentoLivre = $state(false);
  erro = $state<string | null>(null);
  #leitura: Promise<void> | null = null;

  carregar(): Promise<void> {
    this.#leitura ??= this.#ler();
    return this.#leitura;
  }

  async #ler(): Promise<void> {
    const [qualidade, animadas] = await Promise.allSettled([coverQualityGet(), coverAnimatedGet()]);
    if (qualidade.status === 'fulfilled') this.qualidade = qualidade.value.quality;
    if (animadas.status === 'fulfilled') this.animadas = animadas.value.animated;
    if (qualidade.status === 'rejected' || animadas.status === 'rejected') {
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

  async definirQualidade(qualidade: CoverQualityId): Promise<boolean> {
    this.erro = null;
    try {
      const salva = await coverQualitySet(qualidade);
      this.qualidade = salva.quality;
      return true;
    } catch (erro) {
      this.erro = descreverErroDePreferencia(erro);
      return false;
    }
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
