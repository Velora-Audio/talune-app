import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import Progresso from './Progresso.svelte';

describe('Progresso', () => {
  it('expõe decorrido e total como tempo legível por máquina', () => {
    const { body } = render(Progresso, {
      props: {
        exibicaoMs: 96_000,
        duracaoMs: 252_000,
        fracao: 96_000 / 252_000,
        desabilitado: false,
        aoPedir: () => {},
        aoConfirmar: () => {},
        aoCancelar: () => {},
      },
    });

    expect(body).toContain('datetime="PT1M36S">1:36</time>');
    expect(body).toContain('datetime="PT4M12S">4:12</time>');
  });

  it('sem duração, omite o datetime e mostra o travessão', () => {
    const { body } = render(Progresso, {
      props: {
        exibicaoMs: 0,
        duracaoMs: 0,
        fracao: 0,
        desabilitado: true,
        aoPedir: () => {},
        aoConfirmar: () => {},
        aoCancelar: () => {},
      },
    });

    expect(body).not.toContain('datetime=');
    expect(body).toContain('–');
  });

  it('na borda da pill mantém o slider e esconde os tempos até hover ou foco', () => {
    const { body } = render(Progresso, {
      props: {
        exibicaoMs: 96_000,
        duracaoMs: 252_000,
        fracao: 96_000 / 252_000,
        desabilitado: false,
        embutido: true,
        aoPedir: () => {},
        aoConfirmar: () => {},
        aoCancelar: () => {},
      },
    });
    const css = readFileSync(new URL('./Progresso.svelte', import.meta.url), 'utf8');

    expect(body).toContain('data-variante="embutida"');
    expect(body).toContain('role="slider"');
    expect(body).toContain('aria-valuetext="1:36 de 4:12"');
    expect(body).toContain('datetime="PT1M36S"');
    expect(body).toContain('datetime="PT4M12S"');
    expect(css).toContain('.tempos');
    expect(css).toContain(':hover .tempos');
    expect(css).toContain(':focus-within .tempos');
    expect(css).toContain('var(--tl-color-text-secondary)');
  });

  it('pinta a barra pelo tier que o core manda e fica neutra sem tier', () => {
    const base = {
      exibicaoMs: 1_000,
      duracaoMs: 10_000,
      fracao: 0.1,
      desabilitado: false,
      aoPedir: () => {},
      aoConfirmar: () => {},
      aoCancelar: () => {},
    };
    for (const tier of ['lossy', 'lossless', 'hi_res']) {
      const { body } = render(Progresso, { props: { ...base, tier } });
      expect(body).toContain(`data-tier="${tier}"`);
    }
    expect(render(Progresso, { props: { ...base, tier: null } }).body).not.toContain('data-tier');
    expect(render(Progresso, { props: { ...base, tier: 'outro' } }).body).not.toContain('data-tier');
  });
});
