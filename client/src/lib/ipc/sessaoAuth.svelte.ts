import type { AuthStatus } from './types';

export class SessaoAuth {
  logada = $state(false);
  nome = $state<string | null>(null);
  entradas = $state(0);

  aplicar(status: AuthStatus): void {
    this.logada = status.signedIn;
    this.nome = status.displayName;
  }

  concluirLogin(status: AuthStatus): void {
    this.aplicar(status);
    if (status.signedIn) this.entradas += 1;
  }

  encerrar(): void {
    this.logada = false;
    this.nome = null;
  }
}

export const sessaoAuth = new SessaoAuth();
