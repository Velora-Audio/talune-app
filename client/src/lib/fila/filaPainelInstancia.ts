import {
  libraryHistory,
  onLibraryHistoryChanged,
  onQueueChanged,
  queueGet,
  queuePlay,
  queuePlayList,
  queueSet,
  queueTrack,
} from '../ipc/commands';
import { FilaPainel } from './filaPainel.svelte';

export const filaPainel = new FilaPainel({
  fila: queueGet,
  faixa: queueTrack,
  historico: libraryHistory,
  tocarLista: queuePlayList,
  tocarFaixa: queuePlay,
  definirFila: queueSet,
  assinarFila: onQueueChanged,
  assinarHistorico: onLibraryHistoryChanged,
});
