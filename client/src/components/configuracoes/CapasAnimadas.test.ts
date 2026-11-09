import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import type { CoverQualityId } from '../../lib/ipc/types';
import CapasAnimadas from './CapasAnimadas.svelte';

const fonte = readFileSync(new URL('./CapasAnimadas.svelte', import.meta.url), 'utf8');

function propriedades(parcial: Record<string, unknown> = {}) {
  return {
    qualidade: 'standard' as CoverQualityId | null,
    animadas: true as boolean | null,
    erro: null as string | null,
    aoEscolherQualidade: () => Promise.resolve(true),
    aoAlternarAnimadas: () => Promise.resolve(true),
    ...parcial,
  };
}

describe('CapasAnimadas', () => {
  it('oferece o interruptor de capas animadas com descrição', () => {
    const { body } = render(CapasAnimadas, { props: propriedades() });

    expect(body).toContain('role="switch"');
    expect(body).toContain('Mostra o clipe em qualidade máxima no cabeçalho do álbum');
  });

  it('o interruptor vem marcado quando o core informa ligado', () => {
    const { body } = render(CapasAnimadas, { props: propriedades({ animadas: true }) });

    expect(body).toContain('checked');
  });

  it('com o interruptor desligado', () => {
    const { body } = render(CapasAnimadas, { props: propriedades({ animadas: false }) });

    expect(body).not.toMatch(/<input class="interruptor[^"]*"[^>]*checked/);
  });

  it('sem resposta do core nada fica marcado e fica desabilitado', () => {
    const { body } = render(CapasAnimadas, {
      props: propriedades({ animadas: null }),
    });

    expect(body).not.toContain('checked');
    expect(body).toMatch(/<input class="interruptor[^"]*"[^>]*disabled/);
    expect(body).toContain('não estão disponíveis agora');
  });

  it('erro do core vira alerta', () => {
    const { body } = render(CapasAnimadas, {
      props: propriedades({ erro: 'valor inválido para cover.quality' }),
    });

    expect(body).toContain('role="alert"');
    expect(body).toContain('valor inválido para cover.quality');
  });

  it('explica que a troca vale para os próximos álbuns e que o peso é estimativa', () => {
    const { body } = render(CapasAnimadas, { props: propriedades() });

    expect(body).toContain('A troca vale para os próximos álbuns abertos');
    expect(body).toContain('Os pesos são estimativas');
  });

  it('tripwire: só token no CSS, sem HTML injetado e sem rede', () => {
    const css = fonte.slice(fonte.indexOf('<style>'));

    expect(fonte).not.toContain('{@html');
    expect(fonte).not.toContain('fetch(');
    expect(css).not.toMatch(/#[0-9a-fA-F]{3,8}\b/);
    expect(css).not.toMatch(/\d(px|rem|em)\b/);
    expect(css).toContain('var(--tl-');
  });
});
