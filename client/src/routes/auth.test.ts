import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import Auth from './Auth.svelte';

const fonte = readFileSync(new URL('./Auth.svelte', import.meta.url), 'utf8');

describe('tela de auth', () => {
  it('abre com um único convite: Entrar com TIDAL', () => {
    const { body } = render(Auth);

    expect(body).toContain('Entrar com TIDAL');
    expect(body).toContain('data-focus-key="route-auth"');
    expect(body).not.toContain('Criar conta');
  });

  it('mantém o h1 só para leitor de tela, com o foco da rota', () => {
    const { body } = render(Auth);

    expect(body).toContain(
      '<h1 id="auth-title" class="tl-visualmente-oculto" data-focus-key="route-auth" tabindex="-1">Login</h1>',
    );
    expect(body.match(/<h1/g)).toHaveLength(1);
  });

  it('oferece só o modo janela do app (device removido: sem direito no TIDAL)', () => {
    const { body } = render(Auth);

    expect(body).toContain('Entrar com TIDAL');
    expect(body).not.toContain('Usar código');
    expect(body).not.toContain('aria-pressed');
  });

  it('expõe região viva para o estado do login', () => {
    const { body } = render(Auth);

    expect(body).toContain('aria-live="polite"');
  });

  it('deixa o navegador como alternativa secundária, com cópia, cola e envio manual', () => {
    expect(fonte).toContain('Prefere o navegador?');
    expect(fonte).toContain('Copiar endereço');
    expect(fonte).toContain('Colar e completar');
    expect(fonte).toContain('Completar login');
  });

  it('os três caminhos que concluem o login registram a entrada; o status da abertura só lê', () => {
    expect(fonte.match(/sessaoAuth\.concluirLogin\(atual\)/g)).toHaveLength(3);
    expect(fonte.match(/sessaoAuth\.aplicar\(atual\)/g)).toHaveLength(1);
    expect(fonte).toContain('estado = estadoInicial(atual);\n        sessaoAuth.aplicar(atual);');
  });

  it('falha ao ler o status na abertura cai no convite, nunca em erro', () => {
    expect(fonte).toContain(".catch(() => {\n        if (ativo) estado = 'ocioso';");
  });

  it('mantém a janela embutida como caminho primário e o cancelamento real', () => {
    expect(fonte).toContain('Abrir a janela de novo');
    expect(fonte).toContain('Aguardando autorização…');
    expect(fonte).toContain('onclick={cancelarEmbutido}');
    expect(fonte).toContain('authCancelarEmbutido');
  });
});
