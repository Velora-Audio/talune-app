import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import Volume, { animarPainel, cabeVolumeHorizontal, LARGURA_MINIMA_VOLUME_HORIZONTAL } from './Volume.svelte';

const fonte = readFileSync(new URL('./Volume.svelte', import.meta.url), 'utf8');

function propriedades(parcial: Record<string, unknown> = {}) {
  return {
    nivel: 0.5,
    travado: false,
    conhecido: true,
    mudo: false,
    erro: null,
    aoDefinir: () => {},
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
    expect(body).toMatch(/id="volume-painel"[^>]*hidden/);
  });

  it('painel tem o trilho com porcentagem e o botão de silenciar', () => {
    const { body } = render(Volume, { props: propriedades() });

    expect(body).toContain('role="slider"');
    expect(body).toContain('aria-valuetext="Volume 50%"');
    expect(body).toContain('data-focus-key="tocador-volume"');
    expect(body).toContain('aria-label="Silenciar"');
    expect(body).toContain('aria-pressed="false"');
  });

  it('mudo troca só o ícone e o rótulo, sem cor de destaque', () => {
    const { body } = render(Volume, { props: propriedades({ nivel: 0, mudo: true }) });

    expect(body).toContain('aria-label="Restaurar som"');
    expect(body).toContain('aria-pressed="true"');
    expect(fonte).not.toContain('--tl-color-accent');
  });

  it('volume desconhecido mostra o motivo e trava os controles do painel', () => {
    const { body } = render(Volume, { props: propriedades({ conhecido: false }) });

    expect(body).toContain('Volume ainda não chegou do engine');
    expect(body).toMatch(/aria-label="Silenciar"[^>]*disabled/);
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
    expect(fonte).toContain('animarPainel(painel, true)');
    expect(fonte).toContain('animarPainel(painel, false)');
    animarPainel(null, true);
    animarPainel({} as HTMLElement, true);
  });

  it('fecha com Escape, clique fora e foco fora, devolvendo o foco ao ícone', () => {
    expect(fonte).toContain("evento.key !== 'Escape'");
    expect(fonte).toContain('onpointerdown={aoApontarFora}');
    expect(fonte).toContain('onfocusin={aoFocarFora}');
    expect(fonte).toContain('gatilho?.focus()');
  });

  it('não há duplo clique nem atraso no ícone', () => {
    expect(fonte).not.toContain('ondblclick');
    expect(fonte).not.toContain('INTERVALO_DUPLO_CLIQUE_MS');
    expect(fonte).not.toContain('setTimeout');
  });

  it('clique no ícone abre o painel na hora; no modo horizontal alterna o mudo', () => {
    expect(fonte).toContain('if (horizontal)');
    expect(fonte).toContain('void alternarPainel()');
  });

  it('o mudo do painel é um ícone sem palavra, com aria-label e pressed', () => {
    const painel = fonte.slice(fonte.indexOf('id="volume-painel"'));
    expect(painel).toContain('<Icone');
    expect(painel).not.toContain('>\n      {mudo ?');
    const { body } = render(Volume, { props: propriedades() });
    expect(body).not.toMatch(/>\s*Silenciar\s*</);
    expect(body).toContain('aria-label="Silenciar"');
    const silenciado = render(Volume, { props: propriedades({ mudo: true }) }).body;
    expect(silenciado).not.toMatch(/>\s*Restaurar som\s*</);
    expect(silenciado).toContain('aria-label="Restaurar som"');
  });

  it('painel compacto continua fechando no modo horizontal', () => {
    expect(fonte).toContain('hidden={!aberto || horizontal}');
    expect(fonte).toContain('max-inline-size: calc(var(--tl-space-4xl) * 2)');
    expect(fonte).not.toContain('inline-size: calc(var(--tl-space-4xl) * 3)');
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
