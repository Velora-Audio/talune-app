import { describe, expect, it } from 'vitest';
import { termoBuscaConfiguracoes } from './buscaTermo.svelte';

describe('termo da busca de configurações', () => {
  it('guarda o termo durante a sessão da tela', () => {
    expect(termoBuscaConfiguracoes.valor).toBe('');

    termoBuscaConfiguracoes.valor = 'bit-perfect';

    expect(termoBuscaConfiguracoes.valor).toBe('bit-perfect');

    termoBuscaConfiguracoes.valor = '';
  });
});
