import './styles/index.css';
import { mount } from 'svelte';
import App from './App.svelte';
import { traceUi } from './lib/ipc/commands';
import { instalarRastro } from './lib/ipc/rastro';
import { plataforma } from './lib/janela/plataforma.svelte';

const target = document.getElementById('app');

if (!target) {
  throw new Error('missing #app mount point');
}

export default plataforma.carregar().then(() => {
  if (plataforma.rastro) instalarRastro(window, traceUi);
  return mount(App, { target });
});
