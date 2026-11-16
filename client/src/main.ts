import './styles/index.css';
import { mount } from 'svelte';
import App from './App.svelte';
import { traceUi } from './lib/ipc/commands';
import { ligarAccentSistema } from './lib/ipc/accent';
import { ativarModoNavegador } from './lib/ipc/navegador/ativar';
import { instalarRastro } from './lib/ipc/rastro';
import { plataforma } from './lib/janela/plataforma.svelte';
import { fecharContinuaTocando } from './lib/configuracoes/fecharContinuaTocando.svelte';

const target = document.getElementById('app');

if (!target) {
  throw new Error('missing #app mount point');
}

async function iniciar(elemento: HTMLElement) {
  await ativarModoNavegador();
  await plataforma.carregar();
  await ligarAccentSistema(document.documentElement.style);
  await fecharContinuaTocando.carregar();
  if (plataforma.rastro) instalarRastro(window, traceUi);
  return mount(App, { target: elemento });
}

export default iniciar(target);
