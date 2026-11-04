import { mount } from 'svelte';
import App from './App.svelte';
import './styles/tokens.css';
import './styles/fonts.css';
import './app.css';

const target = document.getElementById('app');

if (!target) {
  throw new Error('missing #app mount point');
}

const app = mount(App, { target });

export default app;
