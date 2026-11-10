import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { ACCENT_EVENT } from './types';

export const VARIAVEL_ACCENT = '--tl-accent-sistema';

export interface RaizDeEstilo {
  setProperty(nome: string, valor: string): void;
  removeProperty(nome: string): void;
}

export function aplicarAccent(raiz: RaizDeEstilo, valor: string | null): boolean {
  if (valor === null || valor.trim() === '') {
    raiz.removeProperty(VARIAVEL_ACCENT);
    return false;
  }
  raiz.setProperty(VARIAVEL_ACCENT, valor);
  return true;
}

export async function carregarAccent(raiz: RaizDeEstilo): Promise<boolean> {
  const valor = await invoke<string | null>('accent_sistema');
  return aplicarAccent(raiz, valor);
}

export function onAccent(handler: (valor: string | null) => void): Promise<UnlistenFn> {
  return listen<string | null>(ACCENT_EVENT, (evento) => handler(evento.payload));
}

export async function ligarAccentSistema(raiz: RaizDeEstilo): Promise<void> {
  try {
    await onAccent((valor) => aplicarAccent(raiz, valor));
    await carregarAccent(raiz);
  } catch {
    aplicarAccent(raiz, null);
  }
}
