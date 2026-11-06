import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';

const aqui = dirname(fileURLToPath(import.meta.url));

function fonte(nome: string): string {
  return readFileSync(join(aqui, nome), 'utf8');
}

describe('barra de navegação', () => {
  it('historico usa pilha interna de rotas do app', () => {
    const historico = fonte('BotaoHistorico.svelte');

    expect(historico).toContain('historico');
    expect(historico).toContain('indiceAtual');
    expect(historico).not.toContain('history.back()');
    expect(historico).not.toContain('history.forward()');
  });

  it('busca é papel search, com atalho e escopo estático', () => {
    const busca = fonte('CampoBusca.svelte');

    expect(busca).toContain('role="search"');
    expect(busca).toContain('<kbd');
    expect(busca).toContain('class="escopo"');
    expect(busca).not.toContain('search(');
  });

  it('conta mostra entrar ou avatar, sem nome inferido', () => {
    const conta = fonte('ContaNav.svelte');

    expect(conta).toContain('Entrar');
    expect(conta).toContain('aria-label="Conta"');
    expect(conta).not.toContain('Criar conta');
  });

  it('app coloca a barra acima do router', () => {
    const app = readFileSync(join(aqui, '../../App.svelte'), 'utf8');
    const barra = app.indexOf('<BarraNav');
    const router = app.indexOf('<Router');

    expect(barra).toBeGreaterThan(-1);
    expect(router).toBeGreaterThan(barra);
    expect(app).toContain('rotulo="Navegação"');
  });
});
