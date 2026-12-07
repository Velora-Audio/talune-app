import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import ModalCompartilhar from './ModalCompartilhar.svelte';

const fonte = readFileSync(new URL('./ModalCompartilhar.svelte', import.meta.url), 'utf8');

function tela(parcial: Record<string, unknown> = {}) {
  return render(ModalCompartilhar, {
    props: {
      link: 'https://talune.audio/tocar/42',
      embed: '<iframe src="https://talune.audio/tocar/42"></iframe>',
      aberto: true,
      aoFechar: () => undefined,
      ...parcial,
    },
  });
}

describe('ModalCompartilhar', () => {
  it('tem 345px, título, nota com quebra, link e Copiar', () => {
    const { body } = tela();

    expect(fonte).toContain('345px');
    expect(fonte).toContain('token-pendente:');
    expect(body).toContain('Compartilhe com quem quiser');
    expect(body).toContain('Qualquer pessoa com o link\npode abrir este conteúdo.');
    expect(body).toContain('value="https://talune.audio/tocar/42"');
    expect(body).toContain('Copiar');
    expect(body).toContain('readonly');
  });

  it('a nota preserva a quebra de linha do fragmento', () => {
    expect(fonte).toContain('pre-line');
  });

  it('copia o link e fecha; a incorporação é uma ação à parte', () => {
    const { body } = tela();

    expect(body).toContain('Copiar código de incorporação');
    expect(fonte).toContain('navigator.clipboard.writeText');
    expect(fonte).toContain('aoFechar()');
    expect(fonte).not.toContain('{@html}');
  });

  it('Esc e clique fora fecham; fechado não desenha nada', () => {
    expect(fonte).toContain("evento.key === 'Escape'");
    expect(fonte).toContain('evento.target');
    expect(tela({ aberto: false }).body).not.toContain('role="dialog"');
    expect(tela({ aberto: false }).body).not.toContain('Compartilhe com quem quiser');
  });
});
