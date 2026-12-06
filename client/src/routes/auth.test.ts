import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import Auth from './Auth.svelte';

const fonte = readFileSync(new URL('./Auth.svelte', import.meta.url), 'utf8');

describe('tela de auth', () => {
  it('abre com o device code como convite principal e o TIDAL como alternativa', () => {
    const { body } = render(Auth);

    expect(body).toContain('Entrar com código');
    expect(body).toContain('Entrar com TIDAL');
    expect(body).toContain('Outras formas de entrar');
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

  it('oferece o device code como caminho principal, sem alternador', () => {
    const { body } = render(Auth);

    expect(body).toContain('Entrar com código');
    expect(body).not.toContain('Usar código');
    expect(body).not.toContain('aria-pressed');
  });

  it('expõe região viva para o estado do login', () => {
    const { body } = render(Auth);

    expect(body).toContain('aria-live="polite"');
  });

  it('deixa o navegador como alternativa secundária, com cópia, cola e envio manual', () => {
    expect(fonte).toContain('auth.navegador.resumo');
    expect(fonte).toContain('auth.endereco.copiar');
    expect(fonte).toContain('auth.colar');
    expect(fonte).toContain('auth.completar');
  });

  it('os quatro caminhos que concluem o login registram a entrada; o status da abertura só lê', () => {
    expect(fonte.match(/sessaoAuth\.concluirLogin\(atual\)/g)).toHaveLength(4);
    expect(fonte.match(/sessaoAuth\.aplicar\(atual\)/g)).toHaveLength(1);
    expect(fonte).toContain('estado = estadoInicial(atual);\n        sessaoAuth.aplicar(atual);');
  });

  it('falha ao ler o status na abertura cai no convite, nunca em erro', () => {
    expect(fonte).toContain(".catch(() => {\n        if (ativo) estado = 'ocioso';");
  });

  it('mantém a janela embutida como alternativa secundária e o cancelamento real', () => {
    expect(fonte).toContain('auth.reabrir');
    expect(fonte).toContain('auth.aguardando');
    expect(fonte).toContain('onclick={cancelarEmbutido}');
    expect(fonte).toContain('authCancelarEmbutido');
  });

  it('inicia o device code como fluxo padrão e abre a página completa', () => {
    expect(fonte).toContain('FLUXO_PADRAO');
    expect(fonte).toContain("authLogin({ flow: 'device' })");
    expect(fonte).toContain('auth.codigo.entrar');
    expect(fonte).toContain('auth.codigo.rotulo');
    expect(fonte).toContain('auth.codigo.abrir');
    expect(fonte).toContain('auth.codigo.aguardando');
    expect(fonte).toContain('verificationUriComplete ?? resposta.verificationUri');
    expect(fonte).toContain('enderecoAutorizacaoDevice(desafio)');
  });

  it('sonda o status no intervalo do desafio (5 s de padrão) até logar ou expirar', () => {
    expect(fonte).toContain('intervaloSonda(desafio)');
    expect(fonte).toContain('setInterval');
    expect(fonte).toMatch(/sondagem = setInterval/);
  });

  it('cancelar a sonda para o timer, limpa o desafio e volta ao convite', () => {
    expect(fonte).toContain('onclick={cancelarDevice}');
    expect(fonte).toContain('auth.codigo.cancelada');
    expect(fonte).toMatch(/function cancelarDevice\(\) \{[^}]*pararSonda\(\)/s);
    expect(fonte).toContain('clearInterval(sondagem)');
  });

  it('limpa a sonda ao desmontar, trocar de fluxo e sair', () => {
    expect(fonte.match(/pararSonda\(\)/g)!.length).toBeGreaterThanOrEqual(5);
  });
});
