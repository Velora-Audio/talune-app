import { describe, expect, it } from 'vitest';
import { HomeSnapshot } from './homeSnapshot.svelte';
import type { CatalogHomePage } from './ipc/types';

function pagina(): CatalogHomePage {
  return {
    sections: [],
    audience: 'user',
    country: 'BR',
    locale: 'pt-BR',
    images: null,
  };
}

function loja() {
  const dados = new Map<string, string>();
  return {
    ler: (chave: string) => dados.get(chave) ?? null,
    gravar: (chave: string, valor: string) => {
      dados.set(chave, valor);
    },
  };
}

function instantanea(conta: string, deps = loja()) {
  return new HomeSnapshot({ conta: () => conta, ...deps });
}

describe('snapshot da home', () => {
  it('salva a página e a recarrega na mesma conta e feed', () => {
    const disco = loja();
    instantanea('ana', disco).salvar('for_you', pagina());

    const recarregada = instantanea('ana', disco);
    recarregada.restaurar('for_you');

    expect(recarregada.pagina).toEqual(pagina());
  });

  it('outra conta espera vazio', () => {
    const disco = loja();
    instantanea('ana', disco).salvar('for_you', pagina());

    const outra = instantanea('bia', disco);
    outra.restaurar('for_you');

    expect(outra.pagina).toBeNull();
  });

  it('outro feed espera vazio', () => {
    const disco = loja();
    instantanea('ana', disco).salvar('for_you', pagina());

    const outra = instantanea('ana', disco);
    outra.restaurar('editorial');

    expect(outra.pagina).toBeNull();
  });
});
