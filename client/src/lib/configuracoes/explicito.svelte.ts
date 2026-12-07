import { PreferenciaLocal } from './preferenciaLocal.svelte';

// Ponto único do filtro de explicit: toggle persistido (padrão desligado,
// como as demais preferências locais) e um predicado aplicado nos átomos
// que renderizam faixas — LinhaFaixa, FaixaPopular e Cartao. Com o filtro
// ligado, o item explícito não renderiza em nenhuma lista ou trilho, sem
// tocar nas rotas.
export const filtrarExplicito = new PreferenciaLocal('talune.filtrar-explicito', false);

export function ocultarExplicito(explicito: boolean | null | undefined): boolean {
  return explicito === true && filtrarExplicito.ligado;
}
