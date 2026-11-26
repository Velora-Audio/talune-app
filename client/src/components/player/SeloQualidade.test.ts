import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { afterEach, describe, expect, it } from 'vitest';
import { seloDeQualidade } from '../../lib/configuracoes/preferenciaLocal.svelte';
import SeloQualidade from './SeloQualidade.svelte';

const fonte = readFileSync(new URL('./SeloQualidade.svelte', import.meta.url), 'utf8');
const css = fonte.slice(fonte.indexOf('<style>'));

afterEach(() => {
  seloDeQualidade.definir(true);
});

describe('SeloQualidade', () => {
  it('com a preferência desligada não renderiza o selo estático', () => {
    seloDeQualidade.definir(false);

    const { body } = render(SeloQualidade, { props: { rotulo: 'Lossless', tier: 'lossless' } });

    expect(body).not.toContain('selo-qualidade');
    expect(body).not.toContain('Lossless');
  });

  it('com a preferência desligada não renderiza o botão do player', () => {
    seloDeQualidade.definir(false);

    const { body } = render(SeloQualidade, {
      props: { rotulo: 'Lossless', tier: 'lossless', aoAbrir: () => {} },
    });

    expect(body).not.toContain('<button');
    expect(body).not.toContain('data-tier');
  });

  it('sem rótulo e sem carregar, não ocupa espaço na barra', () => {
    const { body } = render(SeloQualidade, { props: { rotulo: null, tier: null } });

    expect(body).not.toContain('selo-qualidade');
    expect(body).not.toContain('<span');
  });

  it('carregando sem rótulo, reserva o espaço com placeholder neutro', () => {
    const { body } = render(SeloQualidade, {
      props: { rotulo: null, tier: null, carregando: true },
    });

    expect(body).toContain('selo-reserva');
    expect(body).toContain('aria-hidden="true"');
    expect(body).not.toContain('<button');
  });

  it('com rótulo, carregando não troca o selo pelo placeholder', () => {
    const { body } = render(SeloQualidade, {
      props: { rotulo: 'Lossless', tier: 'lossless', carregando: true },
    });

    expect(body).toContain('Lossless');
    expect(body).not.toContain('selo-reserva');
  });

  it('sem rótulo, nem o tier pinta selo', () => {
    const { body } = render(SeloQualidade, { props: { rotulo: null, tier: 'hi_res' } });

    expect(body).not.toContain('selo-qualidade');
    expect(body).not.toContain('data-tier');
  });

  it('nomeia o botão com o assunto antes do rótulo do tier', () => {
    const { body } = render(SeloQualidade, {
      props: { rotulo: '24-BIT 96KHZ', tier: 'hi_res', aoAbrir: () => {}, aberto: false },
    });

    expect(body).toContain('aria-label="Qualidade do áudio: 24-BIT 96KHZ"');
    expect(body).toContain('aria-haspopup="dialog"');
    expect(body).toContain('aria-expanded="false"');
  });

  it('escreve o rótulo cru do core, sem reescrever a formatação', () => {
    const { body } = render(SeloQualidade, {
      props: { rotulo: '24-BIT 96KHZ', tier: 'hi_res' },
    });

    expect(body).toContain('24-BIT 96KHZ');
  });

  it('pinta a camada pelo tier que o core manda', () => {
    for (const tier of ['lossy', 'lossless', 'hi_res', 'hi_res_192']) {
      const { body } = render(SeloQualidade, { props: { rotulo: 'Selo', tier } });

      expect(body).toContain(`data-tier="${tier}"`);
    }
  });

  it('exibe o rótulo AAC que o core manda para lossy', () => {
    for (const rotulo of ['AAC 320 kbps', 'AAC 96 kbps']) {
      const { body } = render(SeloQualidade, { props: { rotulo, tier: 'lossy' } });

      expect(body).toContain(rotulo);
      expect(body).toContain('data-tier="lossy"');
    }
  });

  it('24/192 tem tom próprio misturando hi-res com danger', () => {
    const css = readFileSync(new URL('./SeloQualidade.svelte', import.meta.url), 'utf8');

    expect(css).toContain("[data-tier='hi_res_192']");
    expect(css).toContain('color-mix(in oklab, var(--tl-color-quality-hi-res) 58%, var(--tl-color-danger))');
  });

  it('tier desconhecido cai na camada neutra, sem atributo', () => {
    const { body } = render(SeloQualidade, { props: { rotulo: 'Selo', tier: 'master' } });

    expect(body).not.toContain('data-tier');
  });

  it('tier é opcional: sem ele o selo continua neutro', () => {
    const { body } = render(SeloQualidade, { props: { rotulo: 'Lossless' } });

    expect(body).toContain('Lossless');
    expect(body).not.toContain('data-tier');
  });

  it('a pílula carrega o ponto que ancora a cor do tier', () => {
    const { body } = render(SeloQualidade, { props: { rotulo: 'Lossless', tier: 'lossless' } });

    expect(body).toMatch(/class="ponto[^"]*"/);
    expect(css).toContain('.ponto');
  });

  it('a cor nasce do token do tier por color-mix, sem hex autoral', () => {
    expect(css).toContain('color-mix(in oklab');
    expect(css).not.toMatch(/#[0-9a-f]{3,8}\b/i);
    expect(css).toContain('--selo-cor: var(--tl-color-quality-low)');
    expect(css).toContain('--selo-cor: var(--tl-accent-efetivo)');
    expect(css).toContain('--selo-cor: var(--tl-color-quality-hi-res)');
  });

  it('sem aoAbrir continua selo estático, sem botão nem diálogo', () => {
    const { body } = render(SeloQualidade, { props: { rotulo: 'Lossless', tier: 'lossless' } });

    expect(body).toContain('<span');
    expect(body).not.toContain('<button');
    expect(body).not.toContain('aria-haspopup');
  });

  it('com aoAbrir vira botão de diálogo com foco endereçável', () => {
    const { body } = render(SeloQualidade, {
      props: { rotulo: 'Lossless', tier: 'lossless', aoAbrir: () => {} },
    });

    expect(body).toContain('<button');
    expect(body).toContain('aria-haspopup="dialog"');
    expect(body).toContain('data-focus-key="tocador-qualidade"');
    expect(body).toContain('Lossless');
    expect(body).toContain('data-tier="lossless"');
  });

  it('propaga o estado aberto para o leitor de tela', () => {
    const aberto = render(SeloQualidade, {
      props: { rotulo: 'Lossless', aoAbrir: () => {}, aberto: true },
    });
    const fechado = render(SeloQualidade, {
      props: { rotulo: 'Lossless', aoAbrir: () => {}, aberto: false },
    });

    expect(aberto.body).toContain('aria-expanded="true"');
    expect(fechado.body).toContain('aria-expanded="false"');
  });

  it('sem rótulo, nem o botão ocupa espaço na barra', () => {
    const { body } = render(SeloQualidade, {
      props: { rotulo: null, tier: 'hi_res', aoAbrir: () => {} },
    });

    expect(body).not.toContain('selo-qualidade');
    expect(body).not.toContain('<button');
  });

  it('o botão do selo não reseta a fonte pequena do badge', () => {
    const css = readFileSync(new URL('./SeloQualidade.svelte', import.meta.url), 'utf8');

    expect(css).not.toContain('font: inherit');
    expect(css).toContain('font-size: var(--tl-type-badge-size)');
  });
});
