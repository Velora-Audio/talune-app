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
  vi.mocked(clientInfo).mockResolvedValueOnce({ version: '0.0.0', plataforma: sistema, material: null, trace: false });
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

  it('depois de concluir o login, vai sempre para a Música; abrir já logado não redireciona', () => {
    expect(fonte).toContain("import { irAposLogin } from './lib/router/aposLogin'");
    expect(fonte).toContain('const entradas = sessaoAuth.entradas;');
    expect(fonte).toContain('if (entradas === 0) return;');
    expect(fonte).toContain('irAposLogin((rota) => void push(rota))');
    expect(fonte).not.toContain('router.location');
  });

  it('abre sem a tela de erro: a partida lê o status como leitura, não como entrada', () => {
    expect(fonte).toContain('.then((estado) => sessaoAuth.aplicar(estado))');
    expect(fonte).not.toContain('sessaoAuth.concluirLogin');
  });

  it('liga a barra de espaço ao play/pause só fora de controle interativo', () => {
    expect(fonte).toContain("import { deveAlternarComEspaco } from './lib/tocador/atalhoEspaco'");
    expect(fonte).toContain('<svelte:window onkeydown={aoTeclar} />');
    expect(fonte).toContain('if (!deveAlternarComEspaco(evento)) return;');
    expect(fonte).toContain('evento.preventDefault();');
    expect(fonte).toContain('tocador.alternarReproducao()');
    expect(fonte.indexOf('if (!deveAlternarComEspaco(evento)) return;')).toBeLessThan(
      fonte.indexOf('tocador.alternarReproducao()'),
    );
  });

  it('a tecla L abre e fecha Tocando agora fora de campo de texto', () => {
    expect(fonte).toContain(
      "import { deveAlternarTocandoAgora } from './lib/tocador/atalhoTocandoAgora'",
    );
    expect(fonte).toContain('if (deveAlternarTocandoAgora(evento)) {');
    expect(fonte).toContain('tocandoAgora.alternar();');
    expect(fonte.indexOf('deveAlternarTocandoAgora(evento)')).toBeLessThan(
      fonte.indexOf('deveAlternarComEspaco(evento)'),
    );
  });

  it('monta a tela Tocando agora fora do reprodutor, sem rota nova', () => {
    expect(fonte).toContain("import TocandoAgora from './components/player/TocandoAgora.svelte'");
    expect(fonte).toContain('aberta={temFaixa && tocandoAgora.aberta}');
    expect(fonte).toContain('aoFechar={() => tocandoAgora.fechar()}');
    expect(fonte.indexOf('<TocandoAgora')).toBeGreaterThan(fonte.indexOf('</main>'));
    expect(render(App).body).not.toContain('role="dialog"');
  });

  it('sem faixa a tela cheia não abre e fecha sozinha quando a fila esvazia', () => {
    expect(fonte).toContain("const temFaixa = $derived(tocador.faixaId !== '')");
    expect(fonte).toContain('if (!temFaixa) tocandoAgora.fechar()');
    expect(fonte).toContain("if (tocador.faixaId === '') return;");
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

  it('reprodutor ocupa a largura inteira e fica no rodapé; a pill é que sobrepõe o conteúdo', () => {
    expect(regra('.reprodutor')).toContain('grid-column: 1 / -1');
    expect(regra('.reprodutor')).toContain('grid-row: 1');
    expect(regra('.reprodutor')).toContain('align-self: end');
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
    const base = readFileSync(new URL('./styles/base.css', import.meta.url), 'utf8');
    const inicio = base.indexOf(".reprodutor[data-variante='compacta'] {");
    const fim = base.indexOf('}', inicio);
    const regraBase = base.slice(inicio, fim + 1);

    expect(regraBase).toContain('background-color: var(--tl-color-surface)');
    expect(css).not.toContain('.reprodutor[data-variante=\'compacta\']');
    expect(regra('.reprodutor')).not.toContain('background');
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
    expect(regra('.arrasto-topo')).toContain('z-index: var(--tl-z-toast)');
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

    expect(pill).toContain('grid-column: 1 / -1');
    expect(pill).toContain('grid-row: 1');
    expect(pill).toContain('align-self: end');
  });

  it('a barra não encolhe com a fila aberta: o painel fica acima dela, não ao lado', () => {
    expect(regra('.reprodutor')).toContain('grid-column: 1 / -1');
    expect(regra(".casca[data-variante='completa'] .reprodutor")).not.toContain('grid-column: 2');
  });

  it('com a barra de título do Windows a pill continua na linha do conteúdo', () => {
    const pill = regra(".casca[data-janela='custom'][data-variante='completa'] .reprodutor");

    expect(pill).toContain('grid-row: 2');
  });

  it('a pill flutuante reserva espaço no fim do conteúdo para não cobrir a última linha', () => {
    const principal = regra(".casca[data-variante='completa'] main");

    expect(principal).toContain(
      'padding-block-end: calc(var(--tl-size-mini-player) + var(--tl-space-xl) + var(--tl-space-lg))',
    );
  });

  it('a barra compacta tem linha própria no grid, abaixo do trilho, do conteúdo e da fila', () => {
    expect(regra('.casca')).toContain('grid-template-rows: minmax(0, 1fr) auto');
    expect(regra(".casca[data-janela='custom']")).toContain(
      'grid-template-rows: auto minmax(0, 1fr) auto',
    );
    expect(regra(".casca[data-variante='compacta'] .reprodutor")).toContain('grid-row: 2');
    expect(regra(".casca[data-janela='custom'][data-variante='compacta'] .reprodutor")).toContain(
      'grid-row: 3',
    );
  });

  it('nada reserva espaço para a barra compacta por margem, padding ou variável da fila', () => {
    expect(css).not.toContain("[data-variante='compacta'] .conteudo");
    expect(css).not.toContain("[data-variante='compacta'] .coluna-trilho");
    expect(css).not.toContain("[data-variante='compacta'] main");
    expect(regra(".casca[data-variante='compacta'] .reprodutor")).not.toContain('--fila-recuo');
  });

  it('a altura medida do reprodutor segue exposta para a pill e para a fila sobreposta', () => {
    expect(fonte).toContain('{@attach observarAlturaReprodutor}');
  });

  it('a fila é aside ancorado: terceira coluna em auto, que só tem largura quando há painel', () => {
    const fila = readFileSync(new URL('./components/fila/PainelFila.svelte', import.meta.url), 'utf8');

    expect(regra('.casca')).toContain('grid-template-columns: auto minmax(0, 1fr) auto;');
    expect(fila).toContain('grid-column: 3');
    expect(fila).toContain('grid-row: var(--fila-linha, 1)');
  });

  it('o aside da fila segue a linha do conteúdo: abaixo da barra de título no Windows, até o topo no macOS', () => {
    expect(regra('.casca')).toContain('--fila-linha: 1');
    expect(regra(".casca[data-janela='custom']")).toContain('--fila-linha: 2');
    expect(regra(".casca[data-so='macos']")).toContain('--recuo-topo-fila: var(--tl-space-xxl)');
    expect(regra(".casca[data-janela='custom']")).not.toContain('--recuo-topo-fila');
  });

  it('o reprodutor e a fila ficam acima da tela cheia, e o reprodutor vence pela ordem', () => {
    const fila = readFileSync(new URL('./components/fila/PainelFila.svelte', import.meta.url), 'utf8');

    expect(regra('.reprodutor')).toContain('z-index: var(--tl-z-dialog)');
    expect(regra('.reprodutor')).not.toContain('--tl-z-sticky');
    expect(fila).toContain('z-index: var(--tl-z-dialog)');
    expect(fonte.indexOf('<PainelFila />')).toBeLessThan(
      fonte.indexOf('<section\n    class="reprodutor"'),
    );
  });

  it('na pill o trilho vai até o inferior, sem reserva', () => {
    expect(css).not.toContain(".casca[data-variante='completa'] .coluna-trilho");
  });

  it('a casca anuncia a variante do reprodutor', () => {
    expect(fonte).toContain('data-variante={variante}');
    expect(render(App).body).toMatch(/class="casca[^"]*"[^>]*data-variante="compacta"/);
  });

  it('carrega os tocados recentemente só com sessão, atualiza pelo evento e limpa ao sair', () => {
    expect(fonte).toContain("import { tocadosRecentemente } from './lib/tocadosRecentemente.svelte'");
    expect(fonte).toContain('recentes={tocadosRecentemente.itens}');
    const semSessao = fonte.slice(fonte.indexOf('if (!logada) {'), fonte.indexOf('let ativo = true;'));
    expect(semSessao).toContain('tocadosRecentemente.parar()');
    expect(semSessao).toContain('esvaziarHub()');
    expect(semSessao).toContain('salvos.esquecer()');
    const comSessao = fonte.slice(fonte.indexOf('let ativo = true;'), fonte.indexOf('libraryStats()'));
    expect(comSessao).toContain('tocadosRecentemente.iniciar()');
    expect(fonte.slice(fonte.indexOf('ativo = false;'))).toContain('tocadosRecentemente.parar()');
  });

  it('a barra compacta segue ocupando a largura inteira, agora na linha de baixo', () => {
    expect(regra('.reprodutor')).toContain('grid-column: 1 / -1');
    expect(regra('.reprodutor')).toContain('align-self: end');
    expect(regra(".casca[data-variante='compacta'] .reprodutor")).not.toContain('grid-column');
  });

  it('a carga da sidebar vive em carregarSidebar(), lida na hora do login', () => {
    const inicio = fonte.indexOf('function carregarSidebar()');
    expect(inicio).toBeGreaterThan(-1);
    expect(fonte.indexOf('let ativo = true;')).toBeLessThan(inicio);
    const corpo = fonte.slice(inicio, fonte.indexOf('colecaoSync.garantir()'));
    expect(corpo).toContain('tocadosRecentemente.iniciar()');
    expect(corpo).toContain('libraryStats()');
    expect(corpo).toContain('libraryPlaylists()');
    expect(fonte.indexOf('carregarSidebar();')).toBeLessThan(
      fonte.indexOf('colecaoSync.garantir()'),
    );
  });

  it('após o login, relê stats/playlists quando o sync da coleção resolver', () => {
    expect(fonte).toContain("import { colecaoSync } from './lib/colecaoSync.svelte'");
    expect(fonte).toContain('colecaoSync.garantir()');
    const cadeia = fonte.slice(fonte.indexOf('colecaoSync.garantir()'));
    expect(cadeia).toContain('resposta === null');
    expect(cadeia).toContain('carregarSidebar();');
  });

  it('a releitura tardia do sync não ressuscita dados após logout nem duplica assinatura', () => {
    const cadeia = fonte.slice(fonte.indexOf('colecaoSync.garantir()'));
    expect(cadeia).toContain('!ativo');
    expect(cadeia.slice(cadeia.indexOf('carregarSidebar();'))).toContain('ativo = false;');
    expect(cadeia.slice(cadeia.indexOf('carregarSidebar();'))).toContain(
      'tocadosRecentemente.parar()',
    );
  });
});
