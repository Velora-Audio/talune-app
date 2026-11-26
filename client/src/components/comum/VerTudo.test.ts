import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import VerTudo from './VerTudo.svelte';

const fonte = readFileSync(new URL('./VerTudo.svelte', import.meta.url), 'utf8');

function corpo(propriedades: Record<string, unknown>): string {
  return render(VerTudo, {
    props: { rotulo: 'Ver tudo em Novidades', ...propriedades },
  }).body;
}

describe('VerTudo', () => {
  it('desenha um link quando recebe destino', () => {
    const body = corpo({ href: '#/search' });

    expect(body).toContain('<a');
    expect(body).toContain('href="#/search"');
    expect(body).toContain('>Ver tudo</a>');
    expect(body).toContain('aria-label="Ver tudo em Novidades"');
  });

  it('desenha um botão quando recebe ação e mantém o nome acessível', () => {
    const body = corpo({
      rotulo: 'Ver todos em Álbuns',
      texto: 'Ver menos',
      aoClicar: () => {},
      expandido: true,
    });

    expect(body).toContain('<button');
    expect(body).toContain('type="button"');
    expect(body).toContain('>Ver menos</button>');
    expect(body).toContain('aria-label="Ver todos em Álbuns"');
    expect(body).toContain('aria-expanded="true"');
    expect(body).not.toContain('href=');
  });

  it('vira link sem padding nem borda, com sublinhado só no hover', () => {
    const css = fonte.slice(fonte.indexOf('<style>'));
    const bloco = css.match(/\.ver-tudo \{([^}]*)\}/)?.[1] ?? '';

    expect(bloco).toContain('font-size: var(--tl-type-caption-size)');
    expect(bloco).toContain('text-decoration: none');
    expect(bloco).toContain('min-block-size: var(--tl-size-control-height-desktop)');
    expect(bloco).toContain('border: none');
    expect(bloco).toContain('background-color: transparent');
    expect(bloco).not.toMatch(/padding/);
    expect(bloco).not.toMatch(/border-(?:width|style|color)/);
    expect(css).toMatch(/&:hover \{[^}]*text-decoration: underline;/);
    expect(css).toContain('&:focus-visible');
    expect(css).toContain('outline: var(--tl-size-focus-ring) solid var(--tl-color-focus)');
    expect(css).not.toMatch(/#[0-9a-f]{3,8}\b/i);
  });
});
