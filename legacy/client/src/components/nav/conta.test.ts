import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import ContaNav from './ContaNav.svelte';

describe('ContaNav', () => {
  it('deslogada oferece só Entrar', () => {
    const { body } = render(ContaNav, { props: { logada: false } });

    expect(body).toContain('href="#/auth"');
    expect(body).toContain('Entrar');
    expect(body).not.toContain('Criar conta');
    expect(body).not.toContain('aria-disabled');
  });

  it('logada esconde Entrar e mostra inicial com nome', () => {
    const { body } = render(ContaNav, { props: { logada: true, nome: 'Ana Souza' } });

    expect(body).not.toContain('Entrar');
    expect(body).toContain('Ana Souza');
    expect(body).toContain('>A</span>');
    expect(body).toContain('aria-label="Conta"');
  });

  it('logada sem nome desabilita o controle neutro', () => {
    const { body } = render(ContaNav, { props: { logada: true, nome: null } });

    expect(body).not.toContain('Entrar');
    expect(body).toContain('disabled');
    expect(body).toContain('Conta');
  });

  it('nunca renderiza endereço de email', () => {
    const { body } = render(ContaNav, { props: { logada: true, nome: 'Ana Souza' } });

    expect(body).not.toContain('@');
  });
});
