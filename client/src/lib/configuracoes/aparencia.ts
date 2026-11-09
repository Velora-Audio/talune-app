import { VARIANTES_TOCADOR, modoTocador, type VarianteTocador } from '../ipc/modoTocador.svelte';
import { efeitos } from '../janela/efeitos.svelte';
import { plataforma } from '../janela/plataforma.svelte';

export function definirTransparencia(ligado: boolean): void {
  efeitos.definir(ligado);
  plataforma.aplicarMaterial();
}

export function definirModoTocador(valor: string): void {
  if (!VARIANTES_TOCADOR.some((variante) => variante === valor)) return;
  modoTocador.definir(valor as VarianteTocador);
}
