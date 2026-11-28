import { describe, expect, it, beforeEach } from 'vitest';
import { sessaoAuth } from './sessaoAuth.svelte';

describe('sessão de auth', () => {
  beforeEach(() => {
    sessaoAuth.encerrar();
    sessaoAuth.entradas = 0;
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

  it('começa sem nenhuma entrada concluída', () => {
    expect(sessaoAuth.entradas).toBe(0);
  });

  it('ler o status da partida não conta como entrada', () => {
    sessaoAuth.aplicar({ signedIn: true, displayName: 'Ana Souza' });

    expect(sessaoAuth.logada).toBe(true);
    expect(sessaoAuth.entradas).toBe(0);
  });

  it('concluir o login com sessão confirmada registra a entrada', () => {
    sessaoAuth.concluirLogin({ signedIn: true, displayName: 'Ana Souza' });

    expect(sessaoAuth.logada).toBe(true);
    expect(sessaoAuth.nome).toBe('Ana Souza');
    expect(sessaoAuth.entradas).toBe(1);
  });

  it('concluir o login sem sessão confirmada não registra entrada', () => {
    sessaoAuth.concluirLogin({ signedIn: false, displayName: null });

    expect(sessaoAuth.logada).toBe(false);
    expect(sessaoAuth.entradas).toBe(0);
  });

  it('cada login concluído soma uma entrada', () => {
    sessaoAuth.concluirLogin({ signedIn: true, displayName: null });
    sessaoAuth.encerrar();
    sessaoAuth.concluirLogin({ signedIn: true, displayName: null });

    expect(sessaoAuth.entradas).toBe(2);
  });

  it('encerrar limpa nome e sessão', () => {
    sessaoAuth.aplicar({ signedIn: true, displayName: 'Ana Souza' });

    sessaoAuth.encerrar();

    expect(sessaoAuth.logada).toBe(false);
    expect(sessaoAuth.nome).toBeNull();
  });
});
