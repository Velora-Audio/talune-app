import { describe, expect, it, vi } from 'vitest';
import { destinoAposLogin, irAposLogin } from './aposLogin';

describe('destino depois do login', () => {
  it('sai da tela de auth para a Música', () => {
    expect(destinoAposLogin('/auth')).toBe('/');
  });

  it.each([
    '/',
    '/search',
    '/explore',
    '/feed',
    '/library',
    '/library/albums',
    '/detail/abc',
    '/artist/1/albums',
    '/queue',
    '/settings',
    '/settings/conta',
  ])('fica em %s', (rota) => {
    expect(destinoAposLogin(rota)).toBeNull();
  });

  it('não confunde rota que só começa com auth', () => {
    expect(destinoAposLogin('/authors')).toBeNull();
  });
});

describe('ir depois do login', () => {
  it('navega para a Música quando está em /auth', () => {
    const ir = vi.fn();

    irAposLogin('/auth', ir);

    expect(ir).toHaveBeenCalledTimes(1);
    expect(ir).toHaveBeenCalledWith('/');
  });

  it('não navega quando já está numa rota de conteúdo', () => {
    const ir = vi.fn();

    irAposLogin('/library', ir);
    irAposLogin('/detail/abc', ir);

    expect(ir).not.toHaveBeenCalled();
  });
});
