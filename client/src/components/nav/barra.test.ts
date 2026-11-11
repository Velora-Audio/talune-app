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

  it('busca é papel search, só campo, atalho e lupa, sem selo de escopo', () => {
    const busca = fonte('CampoBusca.svelte');

    expect(busca).toContain('role="search"');
    expect(busca).toContain('<kbd');
    expect(busca).not.toContain('estadoEscopoBusca');
    expect(busca).not.toContain('alternarEscopo');
    expect(busca).not.toContain('proximoEscopo');
    expect(busca).not.toContain('rotuloDoEscopo');
    expect(busca).not.toContain('class="escopo"');
    expect(busca).not.toContain('snippet escopo');
    expect(busca).not.toContain('search(');
  });

  it('o placeholder segue o escopo da página', () => {
    const busca = fonte('CampoBusca.svelte');

    expect(busca).toContain("get('escopo')");
    expect(busca).toContain("'Buscar na minha biblioteca'");
    expect(busca).toContain('placeholder={placeholder}');
  });

  it('Enter preserva o escopo e descarta o tipo', () => {
    const busca = fonte('CampoBusca.svelte');

    expect(busca).toContain("void push(destinoBusca(texto))");
    expect(busca).toContain("set('escopo', 'library')");
    expect(busca).not.toContain("set('tipo'");
  });

  it('busca mantém texto local e só aplica no Enter, sem reescrever com foco', () => {
    const busca = fonte('CampoBusca.svelte');

    expect(busca).toContain('void push(destinoBusca(texto))');
    expect(busca).toContain('rascunho = alvo.value');
    expect(busca).toContain('const texto = $derived(focado ? rascunho : termo)');
    expect(busca).toContain('data-focus-key="busca-campo"');
    expect(busca).toContain('if (focado) return;');
    expect(busca).toContain('value={texto}');
    expect(busca).not.toContain('value={termo}');
    expect(busca).not.toContain('criarBuscaAdiada');
    expect(busca).not.toContain('busca.agendar');
    expect(busca).not.toContain('busca.descarregar');
  });

  it('conta mostra entrar ou avatar, sem nome inferido', () => {
    const conta = fonte('ContaNav.svelte');

    expect(conta).toContain('Entrar');
    expect(conta).toContain('aria-label="Conta"');
    expect(conta).not.toContain('Criar conta');
  });

  it('meio entre setas e busca arrasta a janela só no mac', () => {
    const barra = fonte('BarraNav.svelte');

    expect(barra).toContain("plataforma.sistema === 'macos'");
    expect(barra).toContain('class="arrasto" data-tauri-drag-region');
    expect(barra).toContain('flex: 1 1 auto');
  });

  it('padding da barra também arrasta sem engolir clique', () => {
    const barra = fonte('BarraNav.svelte');
    const inicioNav = barra.indexOf('<nav');
    const fimNav = barra.indexOf('>', inicioNav);
    const inicioGrupo = barra.indexOf('class="grupo"');
    const fimGrupo = barra.indexOf('>', inicioGrupo);
    const inicioLado = barra.indexOf('class="lado"');
    const fimLado = barra.indexOf('>', inicioLado);

    expect(barra.slice(inicioNav, fimNav)).toContain('data-tauri-drag-region');
    expect(barra.slice(inicioGrupo, fimGrupo)).toContain('data-tauri-drag-region');
    expect(barra.slice(inicioLado, fimLado)).toContain('data-tauri-drag-region');
    expect(barra).not.toMatch(/<(button|input)[^>]*data-tauri-drag-region/);
  });

  it('app coloca a barra acima do router', () => {
    const app = readFileSync(join(aqui, '../../App.svelte'), 'utf8');
    const barra = app.indexOf('<BarraNav');
    const router = app.indexOf('<Router');

    expect(barra).toBeGreaterThan(-1);
    expect(router).toBeGreaterThan(barra);
    expect(app).toContain('rotulo="Navegação"');
  });

  it('a barra gruda no topo da rolagem e não pinta fundo próprio', () => {
    const css = fonte('BarraNav.svelte');
    const regra = css.slice(css.indexOf('  .barra {'), css.indexOf('\n  }', css.indexOf('  .barra {')));

    expect(regra).toContain('position: sticky');
    expect(regra).toContain('inset-block-start: 0');
    expect(regra).not.toContain('background');
  });
});
