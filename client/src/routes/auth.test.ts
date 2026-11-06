import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import Auth from './Auth.svelte';

describe('tela de auth', () => {
  it('abre com um único convite: Entrar com TIDAL', () => {
    const { body } = render(Auth);

    expect(body).toContain('Entrar com TIDAL');
    expect(body).toContain('data-focus-key="route-auth"');
    expect(body).not.toContain('Criar conta');
  });

  it('oferece os dois modos de autorização do shell', () => {
    const { body } = render(Auth);

    expect(body).toContain('Usar código');
    expect(body).toContain('Autorizar no navegador');
    expect(body).toContain('aria-pressed');
  });

  it('expõe região viva para o estado do login', () => {
    const { body } = render(Auth);

    expect(body).toContain('aria-live="polite"');
  });
});
