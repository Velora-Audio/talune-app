import { clientInfo } from '../ipc/commands';
export type Sistema = 'macos' | 'windows' | 'linux' | 'outro';
function sistemaDe(valor: string): Sistema {
  if (valor === 'macos' || valor === 'windows' || valor === 'linux') return valor;
  return 'outro';
}
export class Plataforma {
  sistema = $state<Sistema>('outro');
  carregada = $state(false);
  emTauri = $state(false);
  definir(valor: string): void {
    this.sistema = sistemaDe(valor);
    this.carregada = true;
  }
  async carregar(): Promise<void> {
    try {
      const info = await clientInfo();
      this.definir(info.plataforma);
      this.emTauri = true;
    } catch {
      this.emTauri = false;
      this.definir('outro');
    }
  }
}
export const plataforma = new Plataforma();
