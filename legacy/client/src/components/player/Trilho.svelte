<script lang="ts">
  import {
    ehTeclaTrilho,
    fracaoDeClienteX,
    fracaoDeClienteY,
    fracaoPorRoda,
    fracaoPorTecla,
    PASSO_TRILHO_PAGINA,
    PASSO_TRILHO_RODA,
    PASSO_TRILHO_TECLA,
    type TeclaTrilho,
  } from '../../lib/tocador/trilho';
  import { deltaRodaPx, ehGestoVertical } from '../../lib/tocador/roda';

  interface Propriedades {
    fracao: number;
    rotulo: string;
    valorTexto: string;
    valorAgora: number;
    valorMaximo: number;
    foco: string;
    orientacao?: 'horizontal' | 'vertical';
    desabilitado?: boolean;
    descricao?: string | null;
    titulo?: string | null;
    passoTecla?: number;
    passoPagina?: number;
    passoRoda?: number;
    aoTecla?: (tecla: TeclaTrilho, fracao: number) => number;
    aoRoda?: (deltaY: number, fracao: number) => number;
    aoArrastar: (fracao: number) => void;
    aoSoltar?: (fracao: number) => void;
    aoCancelar?: () => void;
  }

  let {
    fracao,
    rotulo,
    valorTexto,
    valorAgora,
    valorMaximo,
    foco,
    orientacao = 'horizontal',
    desabilitado = false,
    descricao = null,
    titulo = null,
    passoTecla = PASSO_TRILHO_TECLA,
    passoPagina = PASSO_TRILHO_PAGINA,
    passoRoda = PASSO_TRILHO_RODA,
    aoTecla,
    aoRoda,
    aoArrastar,
    aoSoltar,
    aoCancelar,
  }: Propriedades = $props();

  let arrastando = $state(false);
  let via: HTMLElement | null = $state(null);

  function fracaoDoEvento(evento: PointerEvent, elemento: HTMLElement): number {
    const caixa = (via ?? elemento).getBoundingClientRect();
    if (orientacao === 'vertical') return fracaoDeClienteY(caixa.height, evento.clientY - caixa.top);
    return fracaoDeClienteX(caixa.width, evento.clientX - caixa.left);
  }

  function propor(proxima: number): void {
    if (proxima === fracao) return;
    aoArrastar(proxima);
    aoSoltar?.(proxima);
  }

  function iniciar(evento: PointerEvent): void {
    if (desabilitado || evento.button !== 0) return;
    const elemento = evento.currentTarget;
    if (!(elemento instanceof HTMLElement)) return;
    evento.preventDefault();
    elemento.focus({ preventScroll: true });
    elemento.setPointerCapture(evento.pointerId);
    arrastando = true;
    aoArrastar(fracaoDoEvento(evento, elemento));
  }

  function mover(evento: PointerEvent): void {
    if (!arrastando) return;
    const elemento = evento.currentTarget;
    if (!(elemento instanceof HTMLElement)) return;
    aoArrastar(fracaoDoEvento(evento, elemento));
  }

  function soltar(evento: PointerEvent): void {
    if (!arrastando) return;
    const elemento = evento.currentTarget;
    if (!(elemento instanceof HTMLElement)) return;
    if (elemento.hasPointerCapture(evento.pointerId)) {
      elemento.releasePointerCapture(evento.pointerId);
    }
    arrastando = false;
    aoSoltar?.(fracaoDoEvento(evento, elemento));
  }

  function cancelar(): void {
    if (!arrastando) return;
    arrastando = false;
    aoCancelar?.();
  }

  function teclar(evento: KeyboardEvent): void {
    if (evento.key === 'Escape') {
      if (aoCancelar === undefined) return;
      evento.preventDefault();
      arrastando = false;
      aoCancelar();
      return;
    }
    if (desabilitado || !ehTeclaTrilho(evento.key)) return;
    evento.preventDefault();
    const proxima =
      aoTecla === undefined
        ? fracaoPorTecla(fracao, evento.key, passoTecla, passoPagina)
        : aoTecla(evento.key, fracao);
    propor(proxima);
  }
</script>

<div
  class="trilho"
  role="slider"
  tabindex={desabilitado ? -1 : 0}
  aria-label={rotulo}
  aria-valuemin={0}
  aria-valuemax={valorMaximo}
  aria-valuenow={valorAgora}
  aria-valuetext={valorTexto}
  aria-disabled={desabilitado ? 'true' : undefined}
  aria-orientation={orientacao === 'vertical' ? 'vertical' : undefined}
  aria-describedby={descricao ?? undefined}
  title={titulo ?? undefined}
  data-focus-key={foco}
  data-orientacao={orientacao === 'vertical' ? 'vertical' : undefined}
  data-arrastando={arrastando ? '' : undefined}
  style:--trilho-fracao={fracao}
  onpointerdown={iniciar}
  onpointermove={mover}
  onpointerup={soltar}
  onpointercancel={cancelar}
  onkeydown={teclar}
  {@attach (elemento) => {
    const roda = (evento: WheelEvent) => {
      if (desabilitado || !ehGestoVertical(evento.deltaX, evento.deltaY)) return;
      evento.preventDefault();
      const delta = deltaRodaPx(evento.deltaY, evento.deltaMode);
      const proxima =
        aoRoda === undefined ? fracaoPorRoda(fracao, delta, passoRoda) : aoRoda(delta, fracao);
      propor(proxima);
    };
    elemento.addEventListener('wheel', roda, { passive: false });
    return () => elemento.removeEventListener('wheel', roda);
  }}
>
  <span class="via" bind:this={via} aria-hidden="true"><span class="preenchimento"></span><span class="polegar" aria-hidden="true"></span></span>
</div>

<style>
  .trilho {
    position: relative;
    display: block flex;
    align-items: center;
    inline-size: 100%;
    min-inline-size: 0;
    block-size: var(--tl-space-lg);
    padding-block: var(--tl-space-md);
    margin-block: calc(var(--tl-space-md) * -1);
    border-radius: var(--tl-radius-pill);
    cursor: pointer;
    touch-action: none;

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }

    &[aria-disabled='true'] {
      cursor: default;
      opacity: var(--tl-opacity-disabled);
      pointer-events: none;
    }
  }

  .via {
    position: relative;
    inline-size: 100%;
    block-size: var(--tl-space-xs);
    border-radius: var(--tl-radius-pill);
    background: var(--tl-color-surface-overlay);
  }

  .preenchimento {
    display: block flow;
    inline-size: calc(var(--trilho-fracao) * 100%);
    block-size: 100%;
    border-radius: inherit;
    background: var(--trilho-cor, var(--tl-accent-efetivo));
  }

  .polegar {
    position: absolute;
    inset-block-start: 50%;
    inset-inline-start: calc(var(--trilho-fracao) * 100%);
    inline-size: var(--tl-space-md);
    block-size: var(--tl-space-md);
    border-radius: var(--tl-radius-pill);
    background: var(--tl-color-text-primary);
    box-shadow: 0 0 0 var(--tl-space-xs) color-mix(in oklab, var(--trilho-cor, var(--tl-accent-efetivo)) 18%, transparent);
    opacity: 0;
    pointer-events: none;
    transform: translate(-50%, -50%);
  }

  .trilho[data-orientacao='vertical'] {
    flex-direction: column;
    align-items: center;
    block-size: calc(var(--tl-space-4xl) * 2);
    inline-size: var(--tl-space-lg);
    padding-block: var(--tl-space-md);
    padding-inline: 0;
    margin-block: 0;
    margin-inline: calc(var(--tl-space-md) * -1);
  }

  .trilho[data-orientacao='vertical'] .via {
    display: block flex;
    align-items: end;
    inline-size: var(--tl-space-xs);
    block-size: 100%;
  }

  .trilho[data-orientacao='vertical'] .preenchimento {
    inline-size: 100%;
    block-size: calc(var(--trilho-fracao) * 100%);
  }

  .trilho[data-orientacao='vertical'] .polegar {
    inset-block-start: calc((1 - var(--trilho-fracao)) * 100%);
    inset-inline-start: 50%;
  }

  .trilho:hover .polegar,
  .trilho:focus-visible .polegar,
  .trilho[data-arrastando] .polegar {
    opacity: 1;
  }

  @media (prefers-reduced-motion: no-preference) {
    .polegar {
      transition: opacity var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
