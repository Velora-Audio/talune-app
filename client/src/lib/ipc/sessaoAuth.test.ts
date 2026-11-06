import { describe, expect, it, beforeEach } from 'vitest';
import { sessaoAuth } from './sessaoAuth.svelte';

describe('sessão de auth', () => {
  beforeEach(() => {
    sessaoAuth.encerrar();
  });

  it('começa deslogada e sem nome', () => {
    expect(sessaoAuth.logada).toBe(false);
    expect(sessaoAuth.nome).toBeNull();
  });

  it('aplica o status do shell sem inferir nome', () => {
    sessaoAuth.aplicar({ signedIn: true, displayName: 'Ana Souza' });

    expect(sessaoAuth.logada).toBe(true);
    expect(sessaoAuth.nome).toBe('Ana Souza');
  });

  it('mantém deslogada quando o shell não confirma sessão', () => {
    sessaoAuth.aplicar({ signedIn: false, displayName: 'Ana Souza' });

    expect(sessaoAuth.logada).toBe(false);
    expect(sessaoAuth.nome).toBe('Ana Souza');
  });

  it('encerrar limpa nome e sessão', () => {
    sessaoAuth.aplicar({ signedIn: true, displayName: 'Ana Souza' });

    sessaoAuth.encerrar();

    expect(sessaoAuth.logada).toBe(false);
    expect(sessaoAuth.nome).toBeNull();
  });
});
