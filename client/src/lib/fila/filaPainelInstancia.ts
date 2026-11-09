import { onQueueChanged, queueGet, queuePlayList, queueSet, queueTrack } from '../ipc/commands';
import { FilaPainel } from './filaPainel.svelte';

export const filaPainel = new FilaPainel({
  fila: queueGet,
  faixa: queueTrack,
  tocarLista: queuePlayList,
  definirFila: queueSet,
  assinarFila: onQueueChanged,
});
