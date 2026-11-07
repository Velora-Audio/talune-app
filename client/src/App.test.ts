import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { afterEach, describe, expect, it, vi } from 'vitest';
import App from './App.svelte';
import { clientInfo } from './lib/ipc/commands';
import { plataforma } from './lib/janela/plataforma.svelte';
import { modoTocador } from './lib/ipc/modoTocador.svelte';

vi.mock('./lib/ipc/commands', async (importOriginal) => {
  const real = await importOriginal<typeof import('./lib/ipc/commands')>();
  return { ...real, clientInfo: vi.fn() };
});

const fonte = readFileSync(new URL('./App.svelte', import.meta.url), 'utf8');
const css = fonte.slice(fonte.indexOf('<style>'));

function regra(seletor: string): string {
  const inicio = css.indexOf(`${seletor} {`);
  const fim = css.indexOf('}', inicio);
  return css.slice(inicio, fim + 1);
}

async function emJanela(sistema: string): Promise<void> {
  vi.mocked(clientInfo).mockResolvedValueOnce({ version: '0.0.0', plataforma: sistema });
  await plataforma.carregar();
}

async function noNavegador(): Promise<void> {
  vi.mocked(clientInfo).mockRejectedValueOnce(new Error('IPC indisponível'));
  await plataforma.carregar();
}

afterEach(() => {
  modoTocador.definir('compacta');
  plataforma.definir('outro');
  plataforma.emTauri = false;
});

describe('app', () => {
  it('abre com a barra compacta, sem pill', () => {
    const { body } = render(App);

    expect(body).toContain('data-variante="compacta"');
    expect(body).not.toContain('flutuante');
  });

  it('mostra a pill flutuante quando o modo gravado pede', () => {
    modoTocador.definir('completa');

    const { body } = render(App);

    expect(body).toContain('data-variante="completa"');
    expect(body).toContain('flutuante');
  });

  it('escolhe a variante a partir do modo do tocador', () => {
    expect(fonte).toContain('data-variante={variante}');
    expect(fonte).toContain('modoTocador.variante');
    expect(fonte).not.toContain('style:');
  });

  it('mantém o reprodutor sticky nas duas variantes', () => {
    expect(regra('.reprodutor')).toContain('position: sticky');
    expect(regra('.reprodutor')).toContain('inset-block-end: 0');
  });

  it('reprodutor ocupa a largura inteira abaixo do trilho, como o mock', () => {
    expect(regra('.reprodutor')).toContain('grid-column: 1 / -1');
    expect(regra('.reprodutor')).toContain('grid-row: 2');
    expect(regra('.coluna-trilho')).toContain('grid-row: 1');
    expect(regra('.conteudo')).toContain('grid-row: 1');
  });

  it('cada região rola por conta própria, sem rolagem de página', () => {
    expect(regra('.casca')).toContain('block-size: 100dvb');
    expect(regra('.casca')).toContain('overflow: hidden');
    expect(regra('.coluna-trilho')).toContain('overflow: hidden');
    expect(regra('.conteudo')).toContain('overflow-block: auto');
    expect(regra('main')).not.toContain('overflow');
  });

  it('expõe o reprodutor como região com nome, não como rodapé', () => {
    const { body } = render(App);

    expect(body).toMatch(/<section[^>]*aria-label="Reprodutor"/);
    expect(body).not.toContain('<footer');
  });

  it('só pinta o fundo do reprodutor na barra compacta', () => {
    expect(regra(".reprodutor[data-variante='compacta']")).toContain(
      'background-color: var(--tl-color-surface)',
    );
    expect(regra('.reprodutor')).not.toContain('background');
    expect((css.match(/var\(--tl-color-surface\)/g) ?? []).length).toBe(1);
  });

  it('deixa o main em largura total, com a barra de rolagem na borda', () => {
    const principal = regra('main');

    expect(principal).toContain('max-inline-size: none');
    expect(principal).not.toContain('margin-inline: auto');
    expect(principal).not.toContain('var(--tl-size-content-max)');
  });

  it('preserva o respiro da página e a calha da barra', () => {
    const principal = regra('main');

    expect(principal).toContain('padding-block: var(--tl-space-xl)');
    expect(principal).toContain('padding-inline: var(--tl-size-page-padding)');
    expect(regra('.conteudo')).toContain('scrollbar-gutter: stable');
  });

  it('mostra a barra de título própria só no Windows', async () => {
    await emJanela('windows');
    const outra = render(App).body;

    expect(outra).toContain('data-janela="custom"');
    expect(outra).toContain('data-tauri-drag-region');

    await emJanela('macos');
    const nativa = render(App).body;

    expect(nativa).toContain('data-janela="nativa"');
    expect(nativa).not.toContain('janela-menu');
    expect(nativa).toContain('arrasto');
    expect(nativa).toContain('data-tauri-drag-region');
  });

  it('no navegador e no Linux a janela segue nativa, sem barra própria', async () => {
    await noNavegador();
    const web = render(App).body;

    expect(plataforma.emTauri).toBe(false);
    expect(web).toContain('data-janela="nativa"');
    expect(web).not.toContain('janela-menu');
    expect(web).not.toContain('Controles da janela');

    await emJanela('linux');
    const linux = render(App).body;

    expect(linux).toContain('data-janela="nativa"');
    expect(linux).not.toContain('janela-menu');
    expect(linux).not.toContain('Controles da janela');
  });

  it('no Windows a barra leva hambúrguer, nome e controles da janela', async () => {
    await emJanela('windows');
    const janela = render(App).body;

    expect(janela).toContain('janela-menu');
    expect(janela).toContain('>Talune<');
    expect(janela).toContain('Controles da janela');
    expect(janela).toContain('Minimizar');
    expect(janela).toContain('Maximizar');
    expect(janela).toContain('Fechar');
  });

  it('expõe uma região de arrasto por contêiner, sem filho interativo', async () => {
    await emJanela('windows');
    expect(render(App).body.match(/data-tauri-drag-region/g) ?? []).toHaveLength(4);

    await emJanela('macos');
    const nativa = render(App).body;
    expect(nativa.match(/data-tauri-drag-region/g) ?? []).toHaveLength(5);
    expect(nativa).toMatch(/data-tauri-drag-region[^>]*><\/div>/);
    expect(nativa).not.toMatch(/<(button|input)[^>]*data-tauri-drag-region/);
  });

  it('a barra de navegação e o main rolam juntos, com a barra grudada por cima do conteúdo', () => {
    const corpo = fonte.slice(fonte.indexOf('<div class="conteudo">'), fonte.indexOf('</main>'));

    expect(corpo.indexOf('<BarraNav')).toBeGreaterThan(-1);
    expect(corpo.indexOf('<BarraNav')).toBeLessThan(corpo.indexOf('<main'));
    expect(regra('.conteudo')).toContain('overflow-block: auto');
    expect(regra('.conteudo')).not.toContain('grid-template-rows');
  });

  it('no macOS há uma faixa de arrasto de 30px no topo, abaixo do toggle', () => {
    expect(fonte).toContain("{#if plataforma.sistema === 'macos'}");
    expect(regra('.arrasto-topo')).toContain('position: fixed');
    expect(regra('.arrasto-topo')).toContain('inset-inline: 0');
    expect(regra('.arrasto-topo')).toContain(
      'block-size: calc(var(--tl-space-xxl) - var(--tl-space-xxs))',
    );
    expect(regra('.arrasto-topo')).not.toContain('z-index');
  });

  it('deixa o main em largura total, com a barra de rolagem na borda', () => {
    const principal = regra('main');

    expect(principal).toContain('max-inline-size: none');
    expect(principal).not.toContain('margin-inline: auto');
    expect(principal).not.toContain('var(--tl-size-content-max)');
  });

  it('preserva o respiro da página e a calha da barra', () => {
    const principal = regra('main');

    expect(principal).toContain('padding-block: var(--tl-space-xl)');
    expect(principal).toContain('padding-inline: var(--tl-size-page-padding)');
    expect(regra('.conteudo')).toContain('scrollbar-gutter: stable');
  });

  it('a pill flutuante não ganha linha própria: o trilho e o conteúdo vão até o rodapé', () => {
    const pill = regra(".casca[data-variante='completa'] .reprodutor");

    expect(pill).toContain('grid-column: 2');
    expect(pill).toContain('grid-row: 1');
    expect(pill).toContain('align-self: end');
    expect(pill).not.toContain('1 / -1');
  });

  it('com a barra de título do Windows a pill continua na linha do conteúdo', () => {
    const pill = regra(".casca[data-janela='custom'][data-variante='completa'] .reprodutor");

    expect(pill).toContain('grid-row: 2');
  });

  it('a pill flutuante reserva espaço no fim do conteúdo para não cobrir a última linha', () => {
    const principal = regra(".casca[data-variante='completa'] main");

    expect(principal).toContain(
      'padding-block-end: calc(var(--tl-size-player-bar) + var(--tl-space-xl))',
    );
  });

  it('a casca anuncia a variante do reprodutor', () => {
    expect(fonte).toContain('data-variante={variante}');
    expect(render(App).body).toMatch(/class="casca[^"]*"[^>]*data-variante="compacta"/);
  });

  it('a barra compacta segue ocupando o rodapé inteiro, sob o trilho', () => {
    expect(regra('.reprodutor')).toContain('grid-column: 1 / -1');
    expect(regra('.reprodutor')).toContain('grid-row: 2');
    expect(regra(".reprodutor[data-variante='compacta']")).toContain(
      'background-color: var(--tl-color-surface)',
    );
  });

});
