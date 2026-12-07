import { invoke } from '@tauri-apps/api/core';

const AUTOSTART = 'plugin:autostart';
const NOTIFICACAO = 'plugin:notification';

export interface FaixaNotificada {
  titulo: string;
  artista?: string | null;
  capa?: string | null;
}

export async function autostartLigado(): Promise<boolean> {
  return invoke<boolean>(`${AUTOSTART}|is_enabled`);
}

export async function definirAutostart(ligado: boolean): Promise<void> {
  await invoke(`${AUTOSTART}|${ligado ? 'enable' : 'disable'}`);
}

export async function permissaoNotificacao(): Promise<boolean | null> {
  return invoke<boolean | null>(`${NOTIFICACAO}|is_permission_granted`);
}

export async function notificarTroca(faixa: FaixaNotificada): Promise<void> {
  await invoke(`${NOTIFICACAO}|notify`, {
    options: {
      title: faixa.titulo,
      body: faixa.artista ?? undefined,
      icon: faixa.capa ?? undefined,
    },
  });
}

class Autostart {
  ligado = $state(false);
  erro = $state(false);

  async carregar(): Promise<void> {
    try {
      this.ligado = await autostartLigado();
      this.erro = false;
    } catch {
      this.erro = true;
    }
  }

  async definir(valor: boolean): Promise<boolean> {
    const anterior = this.ligado;
    this.ligado = valor;
    this.erro = false;
    try {
      await definirAutostart(valor);
      return true;
    } catch {
      this.ligado = anterior;
      this.erro = true;
      return false;
    }
  }
}

export const autostart = new Autostart();
