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
});
