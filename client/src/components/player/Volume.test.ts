import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import Volume, {
  animarPainel,
  cabeVolumeHorizontal,
  LARGURA_MINIMA_VOLUME_HORIZONTAL,
  saidaFechaPainel,
} from './Volume.svelte';

const fonte = readFileSync(new URL('./Volume.svelte', import.meta.url), 'utf8');
const estilo = fonte.slice(fonte.indexOf('<style>'));

function propriedades(parcial: Record<string, unknown> = {}) {
  return {
    nivel: 0.5,
    travado: false,
    conhecido: true,
    mudo: false,
    erro: null,
    aoDefinir: () => {},
    aoSoltar: () => {},
    aoAlternarMudo: () => {},
    ...parcial,
  };
}

describe('Volume', () => {
  it('ícone abre um painel fechado por padrão', () => {
    const { body } = render(Volume, { props: propriedades() });

    expect(body).toMatch(/aria-label="Volume"[^>]*aria-expanded="false"/);
    expect(body).toContain('aria-controls="volume-painel"');
    expect(body).toContain('data-focus-key="tocador-volume-abrir"');
    expect(body).toMatch(/id="volume-painel"[^>]*data-aberto="false"/);
    expect(body).not.toMatch(/id="volume-painel"[^>]*hidden/);
  });

  it('painel tem só o trilho, sem leitura numérica visível nem botão de silenciar', () => {
    const { body } = render(Volume, { props: propriedades() });
    const painel = body.slice(body.indexOf('id="volume-painel"'));

    expect(painel).not.toContain('porcentagem');
    expect(painel).not.toMatch(/>\s*50%\s*</);
    expect(painel).not.toMatch(/>\s*—\s*</);
    expect(painel).toContain('aria-valuenow="50"');
    expect(fonte).not.toContain('porcentagem');
    expect(body).toContain('role="slider"');
    expect(body).toContain('aria-valuetext="Volume 50%"');
    expect(body).toContain('data-focus-key="tocador-volume"');
    expect(body).not.toContain('tocador-mudo');
    expect(body).not.toContain('aria-label="Silenciar"');
    expect(body).not.toContain('aria-label="Restaurar som"');
    expect(body).not.toContain('aria-pressed');
  });

  it('mudo troca o glifo do ícone e zera o trilho, sem cor de destaque', () => {
    const { body } = render(Volume, { props: propriedades({ nivel: 0, mudo: true }) });

    expect(body).toContain('bx-volume-mute');
    expect(body).toContain('aria-valuetext="Mudo"');
    expect(fonte).not.toContain('--tl-color-accent');
  });

  it('volume desconhecido mostra o motivo e trava o trilho do painel', () => {
    const { body } = render(Volume, { props: propriedades({ conhecido: false }) });

    expect(body).toContain('Volume ainda não chegou do engine');
    expect(body).toMatch(/role="slider"[^>]*aria-disabled="true"/);
    expect(body).not.toMatch(/aria-label="Volume"[^>]*disabled/);
  });

  it('volume travado pelo engine explica a trava', () => {
    const { body } = render(Volume, { props: propriedades({ travado: true, nivel: 1 }) });

    expect(body).toContain('Volume fixo em 100% pelo engine');
  });

  it('erro de volume vira alerta dentro do painel', () => {
    const { body } = render(Volume, { props: propriedades({ erro: 'pipe caiu' }) });

    expect(body).toContain('role="alert"');
    expect(body).toContain('pipe caiu');
  });

  it('volume horizontal aparece quando há espaço e some quando falta', () => {
    expect(LARGURA_MINIMA_VOLUME_HORIZONTAL).toBe(720);
    expect(cabeVolumeHorizontal(720)).toBe(true);
    expect(cabeVolumeHorizontal(900)).toBe(true);
    expect(cabeVolumeHorizontal(719)).toBe(false);
    expect(cabeVolumeHorizontal(0)).toBe(false);
    expect(cabeVolumeHorizontal(Number.NaN)).toBe(false);
    expect(fonte).toContain('cabeVolumeHorizontal(larguraPai)');
    expect(fonte).toContain('hidden={!horizontal}');
    expect(fonte).toContain('foco="tocador-volume-inline"');
  });

  it('barra horizontal tem largura pequena de tokens e mostra o valor numérico', () => {
    expect(fonte).not.toContain('--tl-size-rail');
    expect(fonte).toContain('class="numero"');
    expect(fonte).toContain('{numero}');
    const { body } = render(Volume, { props: propriedades({ nivel: 1 }) });
    expect(body).toContain('>100</span>');
    const desconhecido = render(Volume, { props: propriedades({ conhecido: false }) });
    expect(desconhecido.body).toContain('>—</span>');
  });

  it('modo estreito abre o painel modal vertical para cima e para baixo', () => {
    expect(fonte).toContain('orientacao="vertical"');
    expect(fonte).toContain('new ResizeObserver');
    expect(fonte).toContain('observador.observe');
    expect(fonte).toContain('observador.disconnect');
  });

  it('animação do painel abre e fecha com WAAPI e respeita movimento reduzido', () => {
    const quadros: unknown[][] = [];
    const elemento = { animate: (...argumentos: unknown[]) => { quadros.push(argumentos); } };
    animarPainel(elemento as unknown as HTMLElement, true);
    animarPainel(elemento as unknown as HTMLElement, false);
    expect(quadros).toHaveLength(2);
    expect(quadros[0]?.[0]).toEqual([
      { opacity: 0, transform: 'translateY(8px) scale(0.96)' },
      { opacity: 1, transform: 'translateY(0) scale(1)' },
    ]);
    expect(quadros[0]?.[1]).toEqual({ duration: 150, easing: 'cubic-bezier(0.2, 0, 0, 1)' });
    expect(quadros[1]?.[0]).toEqual([
      { opacity: 1, transform: 'translateY(0) scale(1)' },
      { opacity: 0, transform: 'translateY(8px) scale(0.96)' },
    ]);
    expect(quadros[1]?.[1]).toEqual({ duration: 150, easing: 'cubic-bezier(0.4, 0, 1, 1)' });
    expect(fonte).toContain('prefers-reduced-motion: reduce');
    expect(fonte).toContain("typeof elemento?.animate === 'function'");
    animarPainel(null, true);
    animarPainel({} as HTMLElement, true);
  });

  it('fecha com Escape, clique fora e foco fora, devolvendo o foco ao ícone', () => {
    expect(fonte).toContain("evento.key !== 'Escape'");
    expect(fonte).toContain('onpointerdown={aoApontarFora}');
    expect(fonte).toContain('onfocusin={aoFocarFora}');
    expect(fonte).toContain('gatilho?.focus()');
  });

  it('sair do popup com o ponteiro fecha; toque e botão apertado não', () => {
    expect(saidaFechaPainel({ pointerType: 'mouse', buttons: 0 })).toBe(true);
    expect(saidaFechaPainel({ pointerType: 'pen', buttons: 0 })).toBe(true);
    expect(saidaFechaPainel({ pointerType: 'touch', buttons: 0 })).toBe(false);
    expect(saidaFechaPainel({ pointerType: 'mouse', buttons: 1 })).toBe(false);
    expect(fonte).toContain("addEventListener('pointerleave', aoSairDoPonteiro)");
    expect(fonte).toContain("removeEventListener('pointerleave', aoSairDoPonteiro)");
    expect(fonte).toMatch(/function aoSairDoPonteiro\(evento: PointerEvent\): void \{\s*if \(aberto && saidaFechaPainel\(evento\)\) fechar\(false\);/);
  });

  it('a folga entre o ícone e o painel faz parte do painel, sem fechar ao atravessar', () => {
    expect(estilo).toMatch(/&::before \{[^}]*inset-block-start: 100%;[^}]*block-size: var\(--tl-space-sm\);/);
  });

  it('o painel anima só opacidade e transform, com tokens, e sem movimento quando reduzido', () => {
    const bloco = estilo.slice(estilo.indexOf('@media (prefers-reduced-motion: no-preference)'));
    const propriedades = [...bloco.matchAll(/^\s+(\S+) var\(--tl-motion-fast\)/gm)].map((achado) => achado[1]);

    expect(estilo).toContain('@media (prefers-reduced-motion: no-preference)');
    expect(new Set(propriedades)).toEqual(new Set(['opacity', 'transform', 'visibility']));
    expect(bloco).toContain('var(--tl-motion-easing-standard)');
    expect(bloco).toContain('var(--tl-motion-easing-exit)');
    expect(bloco).not.toMatch(/transition:\s*all/);
    expect(bloco).not.toMatch(/(inline-size|block-size|width|height|margin|padding|inset|display)\s+var\(--tl-motion/);
    expect(estilo).toContain("&[data-aberto='true']");

    expect(fonte).not.toContain('animarPainel(painel');
  });

  it('não há duplo clique nem atraso no ícone', () => {
    expect(fonte).not.toContain('ondblclick');
    expect(fonte).not.toContain('INTERVALO_DUPLO_CLIQUE_MS');
    expect(fonte).not.toContain('setTimeout');
  });

  it('clique no ícone abre o painel na hora; aberto ou no modo horizontal, alterna o mudo', () => {
    expect(fonte).toContain('if (horizontal)');
    expect(fonte).toContain('void alternarPainel()');
    expect(fonte).toContain('if (aberto)');
    expect(fonte).toContain('aoAlternarMudo()');
  });

  it('popup não tem botão de mudo; mutar é no ícone do player', () => {
    const painel = fonte.slice(fonte.indexOf('id="volume-painel"'));
    expect(painel).toContain('<Trilho');
    expect(painel).not.toContain('<button');
    expect(painel).not.toContain('<Icone');
    expect(painel).not.toContain('tocador-mudo');
    expect(fonte).not.toContain('data-focus-key="tocador-mudo"');
  });

  it('painel compacto continua fechando no modo horizontal', () => {
    expect(fonte).toContain('hidden={horizontal}');
    expect(fonte).toContain('data-aberto={aberto}');
    expect(fonte).toContain('max-inline-size: calc(var(--tl-space-4xl) * 2)');
    expect(fonte).not.toContain('inline-size: calc(var(--tl-space-4xl) * 3)');
  });

  it('o gesto aplica durante o arraste e assenta o valor no soltar', () => {
    expect(fonte).toContain('aoArrastar={aoDefinir}');
    expect(fonte.match(/aoSoltar={aoSoltar}/g)).toHaveLength(2);
  });

  it('mudo mostra o ícone mudo e leva o trilho visual a zero', () => {
    expect(fonte).toContain('const exibido = $derived(mudo && !travado ? 0 : nivel);');
    expect(fonte).toContain('tipoIconeVolume(exibido, travado)');
    expect(fonte).toContain('fracao={exibido}');
    const mudo = render(Volume, { props: propriedades({ nivel: 0.8, mudo: true }) }).body;
    expect(mudo).toContain('bx-volume-mute');
    const baixo = render(Volume, { props: propriedades({ nivel: 0.3 }) }).body;
    expect(baixo).toContain('bx-volume-low');
    const cheio = render(Volume, { props: propriedades({ nivel: 0.5 }) }).body;
    expect(cheio).toContain('bx-volume-full');
  });

  it('mudo com nível guardado expõe ao leitor de tela o mesmo valor que o trilho desenha', () => {
    const { body } = render(Volume, { props: propriedades({ nivel: 0.4, mudo: true }) });

    expect(body).toContain('aria-valuenow="0"');
    expect(body).toContain('aria-valuetext="Mudo"');
    expect(body).toContain('--trilho-fracao: 0');
    expect(body).toContain('>0</span>');
  });

  it.each([0, 0.5, 1])('nível %s alimenta trilho, valor numérico e slider com o mesmo número', (nivel) => {
    const { body } = render(Volume, { props: propriedades({ nivel }) });
    const percentual = String(Math.round(nivel * 100));

    expect(body).toContain(`aria-valuenow="${percentual}"`);
    expect(body).toContain(`>${percentual}</span>`);
    expect(body).toContain(`--trilho-fracao: ${nivel}`);
  });

  it('desenha os glifos de volume preenchidos (bxf), inclusive o travado', () => {
    const mudo = render(Volume, { props: propriedades({ nivel: 0.8, mudo: true }) }).body;
    const baixo = render(Volume, { props: propriedades({ nivel: 0.3 }) }).body;
    const cheio = render(Volume, { props: propriedades({ nivel: 0.5 }) }).body;

    expect(mudo).toContain('class="bxf bx-volume-mute ');
    expect(baixo).toContain('class="bxf bx-volume-low ');
    expect(cheio).toContain('class="bxf bx-volume-full ');
    expect(cheio).not.toMatch(/class="bx bx-/);
    expect(fonte).not.toMatch(/<Icone (?![^>]*preenchido)/);
  });
});
