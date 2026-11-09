import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import { routes } from '../lib/router/routes';
import Explore from './Explore.svelte';

const fonte = readFileSync(new URL('./Explore.svelte', import.meta.url), 'utf8');

describe('tela de explorar', () => {
  it('registra a rota própria na tabela do roteador', () => {
    expect(routes['/explore']).toBe(Explore);
  });

  it('declara o título e o foco da rota', () => {
    const { body } = render(Explore);

    expect(body).toContain('data-focus-key="route-explore"');
    expect(body).toContain('>Explorar</h1>');
    expect(body.replace(/\s+/g, ' ')).toContain('catálogo de exploração');
  });

  it('leva só a áreas que já existem, sem chamar o engine', () => {
    const { body } = render(Explore);
    const destinos = [...body.matchAll(/href="([^"]+)"/g)].map((achado) => achado[1]);

    expect(destinos).toEqual(['#/search', '#/library', '#/']);
    expect(fonte).not.toContain('catalog');
    expect(fonte).not.toContain('engine');
  });
});
