import { clientInfo } from '../ipc/commands';
import { efeitos } from './efeitos.svelte';
export type Sistema = 'macos' | 'windows' | 'linux' | 'outro';
function sistemaDe(valor: string): Sistema {
  if (valor === 'macos' || valor === 'windows' || valor === 'linux') return valor;
  return 'outro';
}
export class Plataforma {
  sistema = $state<Sistema>('outro');
  carregada = $state(false);
  emTauri = $state(false);
  material = $state<string | null>(null);
  rastro = $state(false);
  definir(valor: string): void {
    this.sistema = sistemaDe(valor);
    this.carregada = true;
  }
  aplicarMaterial(): void {
    if (typeof document === 'undefined') return;
    if (this.material && efeitos.ligado) {
      document.documentElement.dataset.material = this.material;
      return;
    }
    delete document.documentElement.dataset.material;
  }
  async carregar(): Promise<void> {
    try {
      const info = await clientInfo();
      this.definir(info.plataforma);
      this.material = info.material ?? null;
      this.rastro = info.trace === true;
      this.aplicarMaterial();
      this.emTauri = true;
    } catch {
      this.emTauri = false;
      this.material = null;
      this.rastro = false;
      this.definir('outro');
    }
  }
}
export const plataforma = new Plataforma();
