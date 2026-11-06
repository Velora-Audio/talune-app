<script lang="ts">
  import {
    dicaVolume,
    nivelPorRoda,
    nivelPorTecla,
    tipoIconeVolume,
    type TeclaVolume,
  } from '../../lib/tocador/maquinaVolume';
  import Icone, { type NomeGlifo } from '../Icone.svelte';

  interface Propriedades {
    nivel: number;
    travado: boolean;
    conhecido: boolean;
    erro: string | null;
    aoDefinir: (nivel: number) => void;
  }

  let { nivel, travado, conhecido, erro, aoDefinir }: Propriedades = $props();

  const bloqueado = $derived(travado || !conhecido);
  const dica = $derived(conhecido ? dicaVolume(nivel, travado) : 'Volume ainda não chegou do engine');
  const nome = $derived(nomeDoIcone(tipoIconeVolume(nivel, travado)));

  function nomeDoIcone(tipo: ReturnType<typeof tipoIconeVolume>): NomeGlifo {
    if (tipo === 'mudo') return 'volume-mudo';
    if (tipo === 'baixo') return 'volume-baixo';
    if (tipo === 'travado') return 'volume-travado';
    return 'volume-alto';
  }

  function teclaVolume(tecla: string): tecla is TeclaVolume {
    return (
      tecla === 'ArrowUp' ||
      tecla === 'ArrowDown' ||
      tecla === 'PageUp' ||
      tecla === 'PageDown' ||
      tecla === 'Home' ||
      tecla === 'End'
    );
  }

</script>

<div
  class="volume"
  {@attach (elemento) => {
    const roda = (evento: WheelEvent) => {
      evento.preventDefault();
      aoDefinir(nivelPorRoda(nivel, evento.deltaY, bloqueado));
    };
    elemento.addEventListener('wheel', roda, { passive: false });
    return () => elemento.removeEventListener('wheel', roda);
  }}
>
  <span class="glifo" aria-hidden="true">
    <Icone {nome} />
  </span>
  <input
    class="trilho-volume"
    type="range"
    data-focus-key="tocador-volume"
    min="0"
    max="1"
    step="0.01"
    value={nivel}
    disabled={bloqueado}
    aria-disabled={bloqueado ? 'true' : undefined}
    aria-label="Volume"
    aria-valuemin={0}
    aria-valuemax={100}
    aria-valuenow={Math.round(nivel * 100)}
    aria-valuetext={dica}
    title={dica}
    aria-describedby={erro ? 'volume-erro' : undefined}
    oninput={(evento) => {
      const alvo = evento.currentTarget;
      if (alvo instanceof HTMLInputElement) aoDefinir(Number(alvo.value));
    }}
    onkeydown={(evento) => {
      if (!teclaVolume(evento.key)) return;
      evento.preventDefault();
      aoDefinir(nivelPorTecla(nivel, evento.key, bloqueado));
    }}
  />
  {#if erro}
    <p id="volume-erro" class="erro" role="alert">{erro}</p>
  {/if}
</div>

<style>
  .volume {
    display: block grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: center;
    gap: var(--tl-space-xs);
    min-inline-size: 0;
  }

  .glifo {
    display: block flex;
    color: var(--tl-color-text-secondary);
  }

  .trilho-volume {
    inline-size: 100%;
    block-size: var(--tl-space-lg);
    margin: 0;
    accent-color: var(--tl-color-accent);
    background: transparent;

    &:disabled {
      opacity: var(--tl-opacity-disabled);
    }
  }

  .erro {
    grid-column: 1 / -1;
    color: var(--tl-color-danger);
    font-size: var(--tl-type-caption-size);
    text-wrap: pretty;
  }
</style>
