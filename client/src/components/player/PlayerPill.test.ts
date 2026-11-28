import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const fonte = readFileSync(new URL('./PlayerPill.svelte', import.meta.url), 'utf8');
const flutuante = readFileSync(new URL('./PlayerFlutuante.svelte', import.meta.url), 'utf8');
const css = fonte.slice(fonte.indexOf('<style>'));
const marcacao = fonte.slice(0, fonte.indexOf('<style>'));

function regra(seletor: string): string {
  const inicio = css.indexOf(`\n  ${seletor} {`);
  if (inicio === -1) return '';
  const fim = css.indexOf('\n  }', inicio);
  return fim === -1 ? '' : css.slice(inicio, fim + 4);
}

describe('PlayerPill', () => {
  it('é o que o modo flutuante monta; a barra compacta segue no PlayerBar', () => {
    expect(flutuante).toContain("import PlayerPill from './PlayerPill.svelte'");
    expect(flutuante).not.toContain('PlayerBar');
  });

  it('ordena transporte, LCD e lado direito como o Apple Music', () => {
    const transporte = marcacao.indexOf('class="transporte"');
    const lcd = marcacao.indexOf('class="lcd"');
    const direita = marcacao.indexOf('class="direita"');

    expect(transporte).toBeGreaterThan(-1);
    expect(lcd).toBeGreaterThan(transporte);
    expect(direita).toBeGreaterThan(lcd);
  });

  it('LCD tem capa pequena, título, artista — álbum e o progresso fino embutido', () => {
    const lcd = marcacao.slice(marcacao.indexOf('class="lcd"'), marcacao.indexOf('class="direita"'));

    expect(lcd).toContain('<FaixaAtual');
    expect(lcd).toContain('lcd');
    expect(lcd).toContain('<Progresso');
    expect(lcd).toContain('embutido');
  });

  it('o LCD repassa a origem da fila ao mesmo componente da barra, sem lógica própria', () => {
    const lcd = marcacao.slice(marcacao.indexOf('class="lcd"'), marcacao.indexOf('class="direita"'));

    expect(lcd).toContain('origem={tocador.origem}');
    expect(fonte).not.toContain('linhaDaOrigem');
    expect(fonte).not.toContain('destinoDaOrigem');
  });

  it('o lado direito tem volume, selo e fila, com a fila fixa na ponta', () => {
    const direita = marcacao.slice(marcacao.indexOf('class="direita"'));

    const volume = direita.indexOf('<Volume');
    const fila = direita.indexOf('foco="tocador-fila"');
    const selo = direita.indexOf('<SeloQualidade');
    expect(volume).toBeGreaterThan(-1);
    expect(selo).toBeGreaterThan(volume);
    expect(fila).toBeGreaterThan(selo);
    expect(direita).toContain('nome="fila"');
    expect(direita).toContain('aoAcionar={() => filaPainel.alternar()}');
  });

  it('o coração abre o lado direito e salva a faixa atual', () => {
    const direita = marcacao.slice(marcacao.indexOf('class="direita"'));

    expect(direita.indexOf('<BotaoSalvarFaixa')).toBeGreaterThan(-1);
    expect(direita.indexOf('<BotaoSalvarFaixa')).toBeLessThan(direita.indexOf('<Volume'));
  });

  it('campo ausente esconde: sem reticências, letra nem dispositivo placeholders', () => {
    expect(marcacao).not.toContain('tocador-acoes');
    expect(marcacao).not.toContain('tocador-letra');
    expect(marcacao).not.toContain('tocador-dispositivo');
  });

  it('o selo não some por largura; só os controles opcionais do transporte saem', () => {
    expect(css).toContain('@container pill');
    const consultas = css.slice(css.indexOf('@container pill'));
    expect(consultas).toContain('.opcional');
    expect(consultas).not.toContain('ancora-qualidade');
    expect(consultas).not.toContain('.volume-slot');
  });

  it('o slot do volume é estreito para o Volume abrir o popup', () => {
    expect(marcacao).toContain('class="volume-slot"');
    expect(regra('.volume-slot')).toContain('flex: none');
  });

  it('mantém os atributos de estado e as intenções do player', () => {
    expect(marcacao).toContain('data-estado={estado}');
    expect(marcacao).toContain('data-tier={tierSelo ?? undefined}');
    expect(marcacao).toContain('aria-busy={tocador.buffering}');
    expect(marcacao).toContain('tocador.alternarReproducao()');
    expect(marcacao).toContain('tocador.definirVolume(nivel)');
    expect(marcacao).toContain('tocador.alternarMudo()');
    expect(marcacao).toContain('tocador.definirQualidade(qualidade)');
  });

  it('é compacta: sem piso de altura da barra e com respiro curto', () => {
    const pill = regra('.pill');

    expect(pill).not.toContain('--tl-size-player-bar');
    expect(pill).toContain('padding-block: var(--tl-space-xs)');
    expect(pill).toContain('border-radius: var(--tl-radius-xl)');
    expect(pill).toContain('box-shadow: var(--tl-elevation-3)');
    expect(pill).toContain('container: pill / inline-size');
  });

  it('o LCD é um bloco arredondado e o progresso fino fica na borda inferior', () => {
    expect(regra('.lcd')).toContain('position: relative');
    expect(regra('.lcd')).toContain('border-radius: var(--tl-radius-md)');
    expect(regra('.progresso')).toContain('position: absolute');
    expect(regra('.progresso')).toContain('inset-block-end');
  });

  it('transições só sem prefers-reduced-motion e sem literais de cor ou medida', () => {
    expect(css).toContain('prefers-reduced-motion: no-preference');
    expect(css).not.toMatch(/#[0-9a-f]{3,8}\b/i);
    expect(css).not.toMatch(/\d+px/);
  });

  it('erro de reprodução vira alerta em linha própria', () => {
    expect(marcacao).toContain('role="alert"');
    expect(regra('.erro')).toContain('grid-area: erro');
  });
});
