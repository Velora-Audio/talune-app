import { idiomaAtual } from './src/lib/i18n/idioma.svelte';
try {
  Object.defineProperty(globalThis.navigator, 'language', { value: 'pt-BR', configurable: true });
} catch {
  try {
    (globalThis as Record<string, unknown>).navigator = { language: 'pt-BR' };
  } catch {
  }
}
idiomaAtual.definir('pt-BR');
