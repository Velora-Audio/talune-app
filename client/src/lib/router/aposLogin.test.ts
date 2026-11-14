import { describe, expect, it, vi } from 'vitest';
import { destinoAposLogin, irAposLogin } from './aposLogin';

describe('destino depois do login', () => {
  it('é sempre a Música', () => {
    expect(destinoAposLogin()).toBe('/');
  });
});

describe('ir depois do login', () => {
  it('navega para a Música uma única vez', () => {
    const ir = vi.fn();

    irAposLogin(ir);

    expect(ir).toHaveBeenCalledTimes(1);
    expect(ir).toHaveBeenCalledWith('/');
  });
});
