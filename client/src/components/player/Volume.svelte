<script module lang="ts">
  export const LARGURA_MINIMA_VOLUME_HORIZONTAL = 720;
  export const INTERVALO_DUPLO_CLIQUE_MS = 220;

  export function cabeVolumeHorizontal(larguraContainer: number): boolean {
    return Number.isFinite(larguraContainer) && larguraContainer >= LARGURA_MINIMA_VOLUME_HORIZONTAL;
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
  import { onDestroy, tick } from 'svelte';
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
    aoAlternarMudo: () => void;
  }

  let { nivel, travado, motivoTrava = null, conhecido, mudo, erro, aoDefinir, aoAlternarMudo }: Propriedades = $props();

  let aberto = $state(false);
  let raiz = $state<HTMLDivElement | null>(null);
  let gatilho = $state<HTMLButtonElement | null>(null);
  let painel = $state<HTMLDivElement | null>(null);
  let larguraPai = $state(0);
  let cliqueAtrasado: ReturnType<typeof setTimeout> | null = null;

  const motivo = $derived(motivoVolumeBloqueado(conhecido, travado, motivoTrava));
  const bloqueado = $derived(motivo !== null);
  const dica = $derived(motivo ?? dicaVolume(nivel, travado));
  const exibido = $derived(mudo && !travado ? 0 : nivel);
  const nome = $derived(nomeDoIcone(tipoIconeVolume(exibido, travado)));
  const numero = $derived(conhecido ? String(Math.round(exibido * 100)) : '—');
  const porcentagem = $derived(conhecido ? `${numero}%` : '—');
  const descricao = $derived(erro ? 'volume-erro' : motivo ? 'volume-motivo' : null);
  const horizontal = $derived(cabeVolumeHorizontal(larguraPai));

  function nomeDoIcone(tipo: ReturnType<typeof tipoIconeVolume>): NomeGlifo {
    if (tipo === 'mudo') return 'volume-mudo';
    if (tipo === 'baixo') return 'volume-baixo';
    if (tipo === 'travado') return 'volume-travado';
    return 'volume-alto';
  }

  function cancelarClique(): void {
    if (cliqueAtrasado === null) return;
    clearTimeout(cliqueAtrasado);
    cliqueAtrasado = null;
  }

  function aoClicarIcone(): void {
    cancelarClique();
    cliqueAtrasado = setTimeout(() => {
      cliqueAtrasado = null;
      if (horizontal) {
        if (conhecido) aoAlternarMudo();
        return;
      }
      void alternarPainel();
    }, INTERVALO_DUPLO_CLIQUE_MS);
  }

  function aoDuploCliqueIcone(): void {
    cancelarClique();
    if (conhecido) aoAlternarMudo();
  }

  onDestroy(cancelarClique);

  async function alternarPainel(): Promise<void> {
    if (aberto) {
      fechar(false);
      animarPainel(painel, false);
      return;
    }
    aberto = true;
    await tick();
    animarPainel(painel, true);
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
    if (aberto && foraDaRaiz(evento.target)) {
      fechar(false);
      animarPainel(painel, false);
    }
  }

  function aoFocarFora(evento: FocusEvent): void {
    if (aberto && foraDaRaiz(evento.target)) {
      fechar(false);
      animarPainel(painel, false);
    }
  }

  function aoTeclar(evento: KeyboardEvent): void {
    if (!aberto || evento.key !== 'Escape' || evento.defaultPrevented) return;
    evento.preventDefault();
    fechar(!foraDaRaiz(document.activeElement));
    animarPainel(painel, false);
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
>
  <button
    type="button"
    class="botao"
    aria-label="Volume"
    aria-expanded={horizontal ? undefined : aberto}
    aria-pressed={horizontal ? mudo : undefined}
    aria-controls={horizontal ? undefined : 'volume-painel'}
    data-focus-key="tocador-volume-abrir"
    title={dica}
    bind:this={gatilho}
    onclick={aoClicarIcone}
    ondblclick={aoDuploCliqueIcone}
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
    <Icone {nome} />
  </button>
  <div class="barra-horizontal" hidden={!horizontal}>
    <Trilho
      fracao={exibido}
      rotulo="Nível do volume"
      valorTexto={dica}
      valorAgora={Math.round(nivel * 100)}
      valorMaximo={100}
      foco="tocador-volume-inline"
      desabilitado={bloqueado}
      {descricao}
      aoTecla={(tecla, fracao) => nivelPorTecla(fracao, tecla, bloqueado)}
      aoRoda={(deltaY, fracao) => nivelPorRoda(fracao, deltaY, bloqueado)}
      aoArrastar={aoDefinir}
    />
    <span class="numero" aria-hidden="true">{numero}</span>
  </div>
  <div
    id="volume-painel"
    class="painel"
    role="group"
    aria-label="Controle de volume"
    tabindex="-1"
    hidden={!aberto || horizontal}
    bind:this={painel}
  >
    {#if motivo}
      <p id="volume-motivo" class="motivo">{motivo}</p>
    {/if}
    <span class="porcentagem" aria-hidden="true">{porcentagem}</span>
    <Trilho
      fracao={exibido}
      rotulo="Nível do volume"
      valorTexto={dica}
      valorAgora={Math.round(nivel * 100)}
      valorMaximo={100}
      foco="tocador-volume"
      orientacao="vertical"
      desabilitado={bloqueado}
      {descricao}
      aoTecla={(tecla, fracao) => nivelPorTecla(fracao, tecla, bloqueado)}
      aoRoda={(deltaY, fracao) => nivelPorRoda(fracao, deltaY, bloqueado)}
      aoArrastar={aoDefinir}
    />
    <button
      type="button"
      class="mudo"
      aria-label={mudo ? 'Restaurar som' : 'Silenciar'}
      aria-pressed={mudo}
      data-focus-key="tocador-mudo"
      disabled={!conhecido}
      onclick={() => aoAlternarMudo()}
    >
      {mudo ? 'Restaurar som' : 'Silenciar'}
    </button>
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

    &[hidden] {
      display: none;
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .mudo {
    padding-block: var(--tl-space-xxs);
    padding-inline: var(--tl-space-sm);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);

    &:hover:not(:disabled) {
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

  .porcentagem {
    inline-size: var(--tl-space-xxl);
    color: var(--tl-color-text-secondary);
    font-family: var(--tl-font-mono);
    font-size: var(--tl-type-caption-size);
    font-variant-numeric: tabular-nums;
    text-align: center;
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
</style>
