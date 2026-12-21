import { reaplicarAccent } from '../ipc/accent';
import { VARIANTES_TOCADOR, modoTocador, type VarianteTocador } from '../ipc/modoTocador.svelte';
import { efeitos } from '../janela/efeitos.svelte';
import { plataforma } from '../janela/plataforma.svelte';
import { accentDoSistema, seloDeQualidade } from './preferenciaLocal.svelte';

export function definirTransparencia(ligado: boolean): void {
  efeitos.definir(ligado);
  plataforma.aplicarMaterial();
}

export function definirAccentDoSistema(ligado: boolean): void {
  accentDoSistema.definir(ligado);
  if (typeof document === 'undefined') return;
  reaplicarAccent(document.documentElement.style);
}

export function definirSeloDeQualidade(visivel: boolean): void {
  seloDeQualidade.definir(visivel);
}

export function definirModoTocador(valor: string): void {
  if (!VARIANTES_TOCADOR.some((variante) => variante === valor)) return;
  modoTocador.definir(valor as VarianteTocador);
}
