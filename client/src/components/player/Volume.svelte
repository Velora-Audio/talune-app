<script module lang="ts">
  export const LARGURA_MINIMA_VOLUME_HORIZONTAL = 720;

  export function cabeVolumeHorizontal(larguraContainer: number): boolean {
    return Number.isFinite(larguraContainer) && larguraContainer >= LARGURA_MINIMA_VOLUME_HORIZONTAL;
  }

  export function saidaFechaPainel(evento: Pick<PointerEvent, 'pointerType' | 'buttons'>): boolean {
    return evento.pointerType !== 'touch' && evento.buttons === 0;
  }

  export function animarPainel(elemento: HTMLElement | null, abrindo: boolean): void {
    if (!(typeof elemento?.animate === 'function')) return;
    if (typeof window !== 'undefined' && window.matchMedia?.('(prefers-reduced-motion: reduce)').matches) return;
    if (abrindo) {
      elemento.animate(
        [
          { opacity: 0, transform: 'translateY(8px) scale(0.96)' },
          { opacity: 1, transform: 'translateY(0) scale(1)' },
        ],
        { duration: 150, easing: 'cubic-bezier(0.2, 0, 0, 1)' },
      );
      return;
    }
    elemento.animate(
      [
        { opacity: 1, transform: 'translateY(0) scale(1)' },
        { opacity: 0, transform: 'translateY(8px) scale(0.96)' },
      ],
      { duration: 150, easing: 'cubic-bezier(0.4, 0, 1, 1)' },
    );
  }
</script>

<script lang="ts">
  import { tick } from 'svelte';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  import {
    dicaVolume,
    motivoVolumeBloqueado,
    nivelPorRoda,
    nivelPorTecla,
    tipoIconeVolume,
  } from '../../lib/tocador/maquinaVolume';
  import { deltaRodaPx, ehGestoVertical } from '../../lib/tocador/roda';
  import Icone, { type NomeGlifo } from '../Icone.svelte';
  import Trilho from './Trilho.svelte';

  interface Propriedades {
    nivel: number;
    travado: boolean;
    motivoTrava?: string | null;
    conhecido: boolean;
    mudo: boolean;
    erro: string | null;
    aoDefinir: (nivel: number) => void;
    aoSoltar: () => void;
    aoAlternarMudo: () => void;
  }

  let { nivel, travado, motivoTrava = null, conhecido, mudo, erro, aoDefinir, aoSoltar, aoAlternarMudo }: Propriedades = $props();

  let aberto = $state(false);
  let raiz = $state<HTMLDivElement | null>(null);
  let gatilho = $state<HTMLButtonElement | null>(null);
  let painel = $state<HTMLDivElement | null>(null);
  let larguraPai = $state(0);

  const dicio = $derived(dicionarioAtivo());
  const motivo = $derived(motivoVolumeBloqueado(conhecido, travado, motivoTrava, dicio));
  const bloqueado = $derived(motivo !== null);
  const exibido = $derived(mudo && !travado ? 0 : nivel);
  const dica = $derived(motivo ?? dicaVolume(exibido, travado, dicio));
  const nome = $derived(nomeDoIcone(tipoIconeVolume(exibido, travado)));
  const numero = $derived(conhecido ? String(Math.round(exibido * 100)) : '—');
  const descricao = $derived(erro ? 'volume-erro' : motivo ? 'volume-motivo' : null);
  const horizontal = $derived(cabeVolumeHorizontal(larguraPai));

  function nomeDoIcone(tipo: ReturnType<typeof tipoIconeVolume>): NomeGlifo {
    if (tipo === 'mudo') return 'volume-mudo';
    if (tipo === 'baixo') return 'volume-baixo';
    if (tipo === 'travado') return 'volume-travado';
    return 'volume-alto';
  }

  function aoClicarIcone(): void {
    if (horizontal) {
      if (conhecido) aoAlternarMudo();
      return;
    }
    if (aberto) {
      aoAlternarMudo();
      return;
    }
    void alternarPainel();
  }

  async function alternarPainel(): Promise<void> {
    if (aberto) {
      fechar(false);
      return;
    }
    aberto = true;
    await tick();
    focarDentro();
  }

  function focarDentro(): void {
    const chave = bloqueado ? null : '[data-focus-key="tocador-volume"]';
    const alvo = chave ? painel?.querySelector<HTMLElement>(chave) : null;
    (alvo ?? painel)?.focus();
  }

  function fechar(devolverFoco: boolean): void {
    aberto = false;
    if (devolverFoco) gatilho?.focus();
  }

  function foraDaRaiz(alvo: EventTarget | null): boolean {
    return !(alvo instanceof Node && raiz?.contains(alvo));
  }

  function aoApontarFora(evento: PointerEvent): void {
    if (aberto && foraDaRaiz(evento.target)) fechar(false);
  }

  function aoFocarFora(evento: FocusEvent): void {
    if (aberto && foraDaRaiz(evento.target)) fechar(false);
  }

  function aoSairDoPonteiro(evento: PointerEvent): void {
    if (aberto && saidaFechaPainel(evento)) fechar(false);
  }

  function aoTeclar(evento: KeyboardEvent): void {
    if (!aberto || evento.key !== 'Escape' || evento.defaultPrevented) return;
    evento.preventDefault();
    fechar(!foraDaRaiz(document.activeElement));
  }

  function medirPai(no: HTMLDivElement): () => void {
    const pai = no.parentElement ?? document.querySelector('.tocador');
    const medir = () => {
      larguraPai = pai instanceof HTMLElement ? pai.clientWidth : window.innerWidth;
    };
    medir();
    const observador = new ResizeObserver(medir);
    if (pai instanceof HTMLElement) observador.observe(pai);
    else observador.observe(document.documentElement);
    return () => observador.disconnect();
  }
</script>

<svelte:window onpointerdown={aoApontarFora} onfocusin={aoFocarFora} onkeydown={aoTeclar} />

<div
  class="volume"
  bind:this={raiz}
  {@attach medirPai}
  {@attach (elemento) => {
    elemento.addEventListener('pointerleave', aoSairDoPonteiro);
    return () => elemento.removeEventListener('pointerleave', aoSairDoPonteiro);
  }}
>
  <button
    type="button"
    class="botao"
    aria-label={t(dicio, 'player.volume')}
    aria-expanded={horizontal ? undefined : aberto}
    aria-pressed={horizontal ? mudo : undefined}
    aria-controls={horizontal ? undefined : 'volume-painel'}
    data-focus-key="tocador-volume-abrir"
    title={dica}
    bind:this={gatilho}
    onclick={aoClicarIcone}
    {@attach (elemento) => {
      const roda = (evento: WheelEvent) => {
        if (bloqueado || !ehGestoVertical(evento.deltaX, evento.deltaY)) return;
        evento.preventDefault();
        aoDefinir(nivelPorRoda(nivel, deltaRodaPx(evento.deltaY, evento.deltaMode), bloqueado));
      };
      elemento.addEventListener('wheel', roda, { passive: false });
      return () => elemento.removeEventListener('wheel', roda);
    }}
  >
    <Icone {nome} preenchido />
  </button>
  <div class="barra-horizontal" hidden={!horizontal}>
    <Trilho
      fracao={exibido}
      rotulo={t(dicio, 'player.volume.nivel')}
      valorTexto={dica}
      valorAgora={Math.round(exibido * 100)}
      valorMaximo={100}
      foco="tocador-volume-inline"
      desabilitado={bloqueado}
      {descricao}
      aoTecla={(tecla, fracao) => nivelPorTecla(fracao, tecla, bloqueado)}
      aoRoda={(deltaY, fracao) => nivelPorRoda(fracao, deltaY, bloqueado)}
      aoArrastar={aoDefinir}
      aoSoltar={aoSoltar}
    />
    <span class="numero" aria-hidden="true">{numero}</span>
  </div>
  <div
    id="volume-painel"
    class="painel"
    role="group"
    aria-label={t(dicio, 'player.volume.controle')}
    tabindex="-1"
    hidden={horizontal}
    data-aberto={aberto}
    bind:this={painel}
  >
    {#if motivo}
      <p id="volume-motivo" class="motivo">{motivo}</p>
    {/if}

    <Trilho
      fracao={exibido}
      rotulo={t(dicio, 'player.volume.nivel')}
      valorTexto={dica}
      valorAgora={Math.round(exibido * 100)}
      valorMaximo={100}
      foco="tocador-volume"
      orientacao="vertical"
      desabilitado={bloqueado}
      {descricao}
      aoTecla={(tecla, fracao) => nivelPorTecla(fracao, tecla, bloqueado)}
      aoRoda={(deltaY, fracao) => nivelPorRoda(fracao, deltaY, bloqueado)}
      aoArrastar={aoDefinir}
      aoSoltar={aoSoltar}
    />
    {#if erro}
      <p id="volume-erro" class="erro" role="alert">{erro}</p>
    {/if}
  </div>
</div>

<style>
  .volume {
    position: relative;
    display: block flex;
    align-items: center;
    gap: var(--tl-space-sm);
    flex: none;
  }

  .botao {
    display: block grid;
    place-items: center;
    flex: none;
    inline-size: var(--tl-size-player-action);
    block-size: var(--tl-size-player-action);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-secondary);

    &:hover:not(:disabled),
    &[aria-expanded='true'] {
      background: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:active:not(:disabled) {
      background: var(--tl-color-overlay-pressed);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }

    &:disabled {
      opacity: var(--tl-opacity-disabled);
      cursor: not-allowed;
    }
  }

  .barra-horizontal {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-sm);
    inline-size: calc(var(--tl-space-4xl) + var(--tl-space-xxl) + var(--tl-space-sm) + var(--tl-space-xl));

    &[hidden] {
      display: none;
    }
  }

  .numero {
    flex: none;
    inline-size: var(--tl-space-xl);
    color: var(--tl-color-text-secondary);
    font-family: var(--tl-font-mono);
    font-size: var(--tl-type-caption-size);
    font-variant-numeric: tabular-nums;
    text-align: end;
  }

  .painel {
    position: absolute;
    inset-block-end: calc(100% + var(--tl-space-sm));
    inset-inline-end: 0;
    z-index: var(--tl-z-overlay);
    display: block grid;
    justify-items: center;
    gap: var(--tl-space-xs);
    inline-size: max-content;
    max-inline-size: calc(var(--tl-space-4xl) * 2);
    padding-block: var(--tl-space-sm);
    padding-inline: var(--tl-space-md);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface-overlay);
    color: var(--tl-color-text-primary);
    box-shadow: var(--tl-elevation-2);
    opacity: 0;
    visibility: hidden;
    transform: translateY(var(--tl-space-sm));
    pointer-events: none;

    &::before {
      content: '';
      position: absolute;
      inset-block-start: 100%;
      inset-inline: 0;
      block-size: var(--tl-space-sm);
    }

    &[data-aberto='true'] {
      opacity: 1;
      visibility: visible;
      transform: none;
      pointer-events: auto;
    }

    &[hidden] {
      display: none;
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .motivo {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    text-wrap: pretty;
  }

  .erro {
    color: var(--tl-color-danger);
    font-size: var(--tl-type-caption-size);
    text-wrap: pretty;
  }

  @media (prefers-reduced-motion: no-preference) {
    .painel {
      transition:
        opacity var(--tl-motion-fast) var(--tl-motion-easing-exit),
        transform var(--tl-motion-fast) var(--tl-motion-easing-exit),
        visibility var(--tl-motion-fast) var(--tl-motion-easing-exit);

      &[data-aberto='true'] {
        transition:
          opacity var(--tl-motion-fast) var(--tl-motion-easing-standard),
          transform var(--tl-motion-fast) var(--tl-motion-easing-standard),
          visibility var(--tl-motion-fast) var(--tl-motion-easing-standard);
      }
    }
  }
</style>
