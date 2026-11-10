import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { accentDoSistema } from '../configuracoes/preferenciaLocal.svelte';
import { ACCENT_EVENT } from './types';

export const VARIAVEL_ACCENT = '--tl-accent-sistema';

let ultimoDoSistema: string | null = null;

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

function registrarAccent(raiz: RaizDeEstilo, valor: string | null): boolean {
  ultimoDoSistema = valor;
  return reaplicarAccent(raiz);
}

export function reaplicarAccent(raiz: RaizDeEstilo): boolean {
  return aplicarAccent(raiz, accentDoSistema.ligado ? ultimoDoSistema : null);
}

export async function carregarAccent(raiz: RaizDeEstilo): Promise<boolean> {
  const valor = await invoke<string | null>('accent_sistema');
  return registrarAccent(raiz, valor);
}

export function onAccent(handler: (valor: string | null) => void): Promise<UnlistenFn> {
  return listen<string | null>(ACCENT_EVENT, (evento) => handler(evento.payload));
}

export async function ligarAccentSistema(raiz: RaizDeEstilo): Promise<void> {
  try {
    await onAccent((valor) => registrarAccent(raiz, valor));
    await carregarAccent(raiz);
  } catch {
    registrarAccent(raiz, null);
  }
}
