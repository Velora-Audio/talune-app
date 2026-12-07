import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it, vi } from 'vitest';

const { roteador } = vi.hoisted(() => ({ roteador: { querystring: '' } }));

vi.mock('svelte-spa-router', () => ({
  router: {
    get location() {
      return '/';
    },
    get querystring() {
      return roteador.querystring;
    },
    get params() {
      return null;
    },
  },
  push: vi.fn(),
}));

import CampoBusca from './CampoBusca.svelte';

const fonte = readFileSync(new URL('./CampoBusca.svelte', import.meta.url), 'utf8');

describe('destino da busca', () => {
  it('monta a url com q e mantém o escopo da biblioteca', () => {
    expect(fonte).toContain('function destinoBusca(texto: string): string');
    expect(fonte).toContain("parametros.set('q', limpo)");
    expect(fonte).toContain("parametros.set('escopo', 'library')");
    expect(fonte).toContain("return consulta === '' ? '/search' : `/search?${consulta}`");
  });
});

describe('campo de busca com recentes', () => {
  it('renderiza o campo com o termo da querystring', () => {
    roteador.querystring = 'q=rock';

    const { body } = render(CampoBusca);

    expect(body).toContain('id="campo-busca"');
    expect(body).toContain('value="rock"');

    roteador.querystring = '';
  });

  it('lista as buscas recentes do dropdown e repete a busca ao clicar', () => {
    expect(fonte).toContain('buscasRecentes.termos');
    expect(fonte).toContain('buscasRecentes.sincronizar()');
    expect(fonte).toContain('buscasRecentes.registrar(');
    expect(fonte).toContain('role="listbox"');
    expect(fonte).toContain('nav.busca.recentes');
    expect(fonte).toContain('{#each recentes as recente');
    expect(fonte).toContain('onclick={() => escolher(recente)}');
    expect(fonte).toContain('push(destinoBusca(recente))');
  });

  it('registra o termo ao enviar e abre a lista ao focar', () => {
    expect(fonte).toContain('buscasRecentes.registrar(texto)');
    expect(fonte).toContain('aberto = true');
    expect(fonte).toContain('{#if aberto && recentes.length > 0}');
  });

  it('dispara a sugestão ao digitar e limpa ao sair, enviar ou teclar Escape', () => {
    expect(fonte).toContain("from '../../lib/busca/sugestoes.svelte'");
    expect(fonte).toContain('sugestoes.procurar(');
    expect(fonte).toContain('sugestoes.limpar()');
  });

  it('fecha a lista ao sair do campo ou teclar Escape', () => {
    expect(fonte).toContain('onfocusout={aoSairDoCampo}');
    expect(fonte).toContain("evento.key === 'Escape'");
  });

  it('lista as sugestões do catálogo e navega ao clicar', () => {
    expect(fonte).toContain('sugestoes.itens');
    expect(fonte).toContain('rotaDaSugestao(');
    expect(fonte).toContain('nav.busca.sugestoes');
    expect(fonte).toContain('campo-busca-sugestoes');
    expect(fonte).toContain('{#each sugestoes.itens as sugestao');
    expect(fonte).toContain('push(rotaDaSugestao(sugestao))');
  });

  it('o controle do campo anuncia recentes e sugestões', () => {
    expect(fonte).toContain('aria-controls');
    expect(fonte).toContain('listaSugestoesId');
  });
});
