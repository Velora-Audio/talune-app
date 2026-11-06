import type { AuthStatus } from './types';

export class SessaoAuth {
  logada = $state(false);
  nome = $state<string | null>(null);

  aplicar(status: AuthStatus): void {
    this.logada = status.signedIn;
    this.nome = status.displayName;
  }

  encerrar(): void {
    this.logada = false;
    this.nome = null;
  }
}

export const sessaoAuth = new SessaoAuth();
