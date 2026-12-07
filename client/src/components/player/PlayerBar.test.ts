import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const fonte = readFileSync(new URL('./PlayerBar.svelte', import.meta.url), 'utf8');
const css = fonte.slice(fonte.indexOf('<style>'));

function regra(seletor: string): string {
  const inicio = css.indexOf(`\n  ${seletor} {`);
  if (inicio === -1) return '';
  const fim = css.indexOf('\n  }', inicio);
  return fim === -1 ? '' : css.slice(inicio, fim + 4);
}

const pill = ".tocador[data-variante='completa']";

describe('PlayerBar', () => {
  it('serve as duas variantes por atributo, sem duplicar componente', () => {
    expect(fonte).toContain('data-variante={variante}');
    expect(css).toContain("[data-variante='completa']");
    expect(css).not.toContain('sobreposta');
  });

  it('mantém a barra compacta transparente, só com o fio do mock dockado', () => {
    const barra = regra('.tocador');

    expect(barra).not.toContain('background');
    expect(barra).toContain('border-block-start');
    expect(barra).not.toContain('box-shadow');
    expect(barra).not.toContain('border-radius');
  });

  it('mantém a pill na altura da barra, sem estourar o teto de 88', () => {
    const superficie = regra(pill);

    expect(superficie).toContain('min-block-size: var(--tl-size-player-bar)');
    expect(superficie).toContain('padding-block: var(--tl-space-xs)');
    expect(superficie).toContain('padding-inline: var(--tl-space-page)');
    expect(superficie).toContain(
      'border-radius: calc(var(--tl-radius-xl) + var(--tl-radius-lg))',
    );
    expect(superficie).toContain('max-inline-size: var(--tl-size-content-max)');
    expect(superficie).toContain('inline-size: 100%');
    expect(superficie).toContain('border');
    expect(superficie).toContain('box-shadow: var(--tl-elevation-3)');
    expect(superficie).not.toContain('transparent');
    expect(superficie).not.toContain('radius-pill');
    expect(superficie).not.toContain('var(--tl-space-xl)');
  });

  it('erro na pill tira a linha de progresso da conta de altura (pai→filho)', () => {
    expect(css).toMatch(/\.tocador\[data-variante='completa'\]:has\(\.erro\)/);
    expect(css).toContain('--progresso-exibivel: none');

    const progresso = readFileSync(new URL('./Progresso.svelte', import.meta.url), 'utf8');
    expect(progresso).toContain('display: var(--progresso-exibivel, block grid)');
  });

  it('fica sem material de fundo nos demais alvos: macOS ainda não testado', () => {
    expect(css).not.toContain(".tocador[data-efeito='");
  });

  it('nenhum efeito de transparência: blur, tinte e canais alfa fora', () => {
    expect(css).not.toContain('backdrop-filter');
    expect(css).not.toContain('transparent');
  });

  it('passa o alvo do efeito por atributo para a próxima camada', () => {
    expect(fonte).toContain("data-efeito={efeitos.ligado ? plataforma.sistema : 'outro'}");
    expect(fonte).toContain("import { efeitos } from '../../lib/janela/efeitos.svelte';");
  });

  it('com efeitos desligados o tocador cai no outo, mesmo na plataforma com material', () => {
    expect(fonte).toContain("data-efeito={efeitos.ligado ? plataforma.sistema : 'outro'}");
    expect(fonte).not.toContain("data-efeito={plataforma.sistema}");
  });

  it('encolhe a pill ociosa para a largura de mini-player e só anima com movimento permitido', () => {
    const ociosa = regra(`${pill}[data-estado='idle']`);

    expect(ociosa).toContain(
      'max-inline-size: calc(var(--tl-size-mobile-min-width) - var(--tl-space-sm))',
    );
    expect(ociosa).toContain('min-block-size: var(--tl-size-mini-player)');
    expect(css).toContain('@media (prefers-reduced-motion: no-preference)');
    expect(css).toContain('var(--tl-motion-base)');
  });

  it('encolhe só sem faixa, nunca com a faixa pausada', () => {
    expect(fonte).toContain('estadoCaixa(tocador.faixaId)');
    expect(fonte).not.toContain('estadoCaixa(tocador.tocando');
  });

  it('esconde transporte e laterais ociosos sem esconder o erro', () => {
    expect(css).toContain(`:not(:has(.erro)) .centro`);
    expect(css).toContain(`.lateral`);
  });

  it('alinha a zona da faixa em duas colunas, com as ações da faixa à direita', () => {
    const zona = regra('.zona');

    expect(zona).toContain('display: block grid');
    expect(zona).toContain('grid-template-columns: minmax(0, 1fr) auto');
    expect(regra('.acoes-faixa')).toContain('gap: var(--tl-space-xs)');
  });

  it('ordena a zona como o TIDAL: faixa, coração e reticências', () => {
    const zona = fonte.slice(fonte.indexOf('<div class="zona">'), fonte.indexOf('<div class="centro">'));
    const ordem = ['<FaixaAtual', '<BotaoSalvarFaixa', 'nome="reticencias"'];
    const posicoes = ordem.map((trecho) => zona.indexOf(trecho));

    expect(posicoes.every((posicao) => posicao !== -1)).toBe(true);
    expect([...posicoes].sort((a, b) => a - b)).toEqual(posicoes);
  });

  it('o coração salva a faixa atual pelo botão compartilhado, sem placeholder desabilitado', () => {
    expect(fonte).toContain('<BotaoSalvarFaixa />');
    expect(fonte).not.toContain('Favoritar chega com o contrato novo');
  });

  it('reticências abrem o menu de ações da faixa atual', () => {
    expect(fonte).toContain('nome="reticencias"');
    expect(fonte).toContain('foco="tocador-acoes"');
    expect(fonte).toContain('MenuContexto');
    expect(fonte).not.toContain('Menu de ações ainda não existe');
  });

  it('play da biblioteca saiu da barra: foi para a rota Biblioteca', () => {
    expect(fonte).not.toContain('tocador-biblioteca');
    expect(fonte).not.toContain('tocarBibliotecaEmbaralhada');
  });

  it('aperta as ações laterais como no mock', () => {
    expect(regra('.lateral')).toContain('gap: var(--tl-space-sm)');
  });

  it('a fila é o último controle da lateral, para o ícone não andar com a largura do selo', () => {
    const lateral = fonte.slice(fonte.indexOf('<div class="lateral">'));
    const volume = lateral.indexOf('<Volume');
    const selo = lateral.indexOf('<SeloQualidade');
    const fila = lateral.indexOf('foco="tocador-fila"');

    expect(volume).toBeGreaterThan(-1);
    expect(selo).toBeGreaterThan(volume);
    expect(fila).toBeGreaterThan(selo);
    expect(lateral.indexOf('</div>', fila)).toBeGreaterThan(fila);
  });

  it('guarda o único play grande para o centro e deixa a biblioteca como ícone', () => {
    const controles = readFileSync(new URL('./Controles.svelte', import.meta.url), 'utf8');

    expect(fonte).not.toContain('destaque');
    expect(controles.match(/destaque/g) ?? []).toHaveLength(1);
  });

  it('mostra o selo com rótulo e tier que vieram do core', () => {
    expect(fonte).toContain('rotulo={tocador.qualidadeRotulo}');
    expect(fonte).toContain('tier={tierSelo}');
    expect(fonte).toContain('tierConhecido(tocador.qualidadeTier)');
    expect(fonte).toContain('data-tier={tierSelo ?? undefined}');
    expect(fonte).toContain('--trilho-cor: var(--tl-color-quality-hi-res)');
    expect(fonte).toContain('class="ancora-qualidade"');
  });

  it('com efeitos desligados o tocador cai no outo, mesmo na plataforma com material', () => {
    expect(fonte).toContain("data-efeito={efeitos.ligado ? plataforma.sistema : 'outro'}");
    expect(fonte).not.toContain("data-efeito={plataforma.sistema}");
  });

  it('não declara tamanho literal no CSS do componente', () => {
    const semPendencias = css
      .split('\n')
      .filter((linha) => !linha.includes('token-pendente'))
      .join('\n');

    expect(semPendencias).not.toMatch(/(?<![\w-])\d+(\.\d+)?px/);
    expect(semPendencias).not.toMatch(/(?<![\w-])\d+(\.\d+)?rem/);
    expect(semPendencias).not.toContain('oklch(');
  });

  it('só fala com o motor quando há um: fora do app não assina nem consulta', () => {
    expect(fonte).toContain("import { plataforma } from '../../lib/janela/plataforma.svelte';");
    expect(fonte).toContain('const parar = plataforma.emTauri ? tocador.assinarEventos() : null;');
    expect(fonte).toContain('if (plataforma.emTauri) void tocador.atualizar();');
    expect(fonte).toContain('parar?.();');
  });

  it('não esconde o selo quando a barra fica estreita', () => {
    expect(fonte).not.toContain('@container tocador (inline-size < 56rem)');
    expect(fonte).not.toMatch(/\.ancora-qualidade\s*\{\s*display:\s*none/);
  });

  it('a letra abre o Tocando agora pelo mecanismo existente', () => {
    expect(fonte).toContain('foco="tocador-letra"');
    expect(fonte).toContain('tocandoAgora.abrir()');
    expect(fonte).not.toContain('Sem comando de letra');
  });

  it('o dispositivo abre a lista de saída do Settings', () => {
    expect(fonte).toContain('foco="tocador-dispositivo"');
    expect(fonte).toContain('DeviceList');
    expect(fonte).toContain('saidaAudio.carregarDispositivos()');
    expect(fonte).toContain('saidaAudio.selecionar(');
    expect(fonte).not.toContain('depende da UI');
  });

  it('nenhum dos três fica desabilitado sem motivo', () => {
    expect(fonte.match(/desabilitado=\{vazio\}/g)?.length).toBeGreaterThanOrEqual(3);
    expect(fonte.match(/motivo=\{motivoVazio\}/g)?.length).toBeGreaterThanOrEqual(3);
    expect(fonte).toContain("t(dicio, 'player.nada-tocando')");
  });

  it('o menu de ações navega ao álbum e ao artista da faixa atual', () => {
    expect(fonte).toContain('destinoDoAlbum(tocador.foto)');
    expect(fonte).toContain('artistasDaFaixa(tocador.foto)');
    expect(fonte).toContain('player.menu.ir-album');
    expect(fonte).toContain('rotulo: artista.nome');
  });

  it('não mostra o ícone Master no player e deixa a folha com as quatro opções', () => {
    expect(fonte).not.toContain('IconeMaster');
    expect(fonte).not.toContain('qualidadesSuportadas');
  });
});
