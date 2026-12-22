<script lang="ts">
  interface Propriedades {
    linhas?: number;
    rotulo?: string;
  }

  let { linhas = 3, rotulo = 'Carregando configurações' }: Propriedades = $props();

  const indices = $derived(Array.from({ length: Math.max(1, linhas) }, (_, indice) => indice));
</script>

<div class="esqueleto" role="status" aria-live="polite">
  <span class="tl-visualmente-oculto">{rotulo}</span>
  {#each indices as indice (indice)}
    <div class="linha" aria-hidden="true">
      <span class="bloco bloco-longo"></span>
      <span class="bloco bloco-curto"></span>
    </div>
  {/each}
</div>

<style>
  .esqueleto {
    display: block grid;
    gap: var(--tl-space-sm);
  }

  .linha {
    display: block grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--tl-space-md);
  }

  .bloco {
    block-size: var(--tl-space-sm);
    border-radius: var(--tl-radius-sm);
    background-color: var(--tl-color-surface-raised);
  }

  .bloco-longo {
    max-inline-size: 30ch;
  }

  .bloco-curto {
    inline-size: calc(var(--tl-space-xxl) + var(--tl-space-lg));
  }

  @media (prefers-reduced-motion: no-preference) {
    .bloco {
      animation: pulsar var(--tl-motion-slow) var(--tl-motion-easing-standard) infinite alternate;
    }
  }

  @keyframes pulsar {
    from {
      opacity: var(--tl-opacity-muted);
    }

    to {
      opacity: 1;
    }
  }
</style>
