<script module lang="ts">
  export type VarianteEsqueleto = 'trilhos' | 'detalhe' | 'lista' | 'grade';
</script>

<script lang="ts">
  interface Propriedades {
    rotulo: string;
    variante?: VarianteEsqueleto;
    quantidade?: number;
  }

  let { rotulo, variante = 'lista', quantidade = 4 }: Propriedades = $props();

  const marcadores = $derived(
    Array.from({ length: Math.max(1, quantidade) }, (_, indice) => indice),
  );
</script>

<div class="esqueleto" data-variante={variante}>
  <p class="tl-visualmente-oculto" role="status">{rotulo}</p>

  {#if variante === 'trilhos'}
    {#each [0, 1] as bloco (bloco)}
      <div class="bloco-trilho" aria-hidden="true">
        <span class="rotulo bloco"></span>

        <div class="fileira">
          {#each marcadores as marcador (marcador)}
            <span class="cartao bloco"></span>
          {/each}
        </div>
      </div>
    {/each}
  {:else if variante === 'detalhe'}
    <div class="detalhe" aria-hidden="true">
      <div class="cabecalho">
        <span class="capa bloco"></span>

        <div class="linhas">
          <span class="texto-curto bloco"></span>
          <span class="texto-titulo bloco"></span>
          <span class="texto-medio bloco"></span>
        </div>
      </div>

      <div class="lista">
        {#each marcadores as marcador (marcador)}
          <span class="faixa bloco"></span>
        {/each}
      </div>
    </div>
  {:else if variante === 'grade'}
    <div class="grade" aria-hidden="true">
      {#each marcadores as marcador (marcador)}
        <span class="cartao bloco"></span>
      {/each}
    </div>
  {:else}
    <div class="lista" aria-hidden="true">
      {#each marcadores as marcador (marcador)}
        <span class="faixa bloco"></span>
      {/each}
    </div>
  {/if}
</div>

<style>
  .esqueleto {
    display: block grid;
    gap: var(--tl-space-xl);
    min-inline-size: 0;
  }

  .bloco {
    display: block flow;
    border-radius: var(--tl-radius-sm);
    background-image: linear-gradient(
      90deg,
      var(--tl-color-surface-raised),
      var(--tl-color-surface-overlay),
      var(--tl-color-surface-raised)
    );
    background-size: 200% 100%;
  }

  .bloco-trilho {
    display: block grid;
    gap: var(--tl-space-md);
    min-inline-size: 0;
  }

  .rotulo {
    inline-size: calc(var(--tl-space-xxxl) * 3);
    block-size: var(--tl-space-lg);
  }

  .fileira {
    display: block flex;
    gap: var(--tl-space-lg);
    min-inline-size: 0;
    overflow: clip;
  }

  .cartao {
    flex: 0 0 calc(var(--tl-space-xxxl) * 4);
    aspect-ratio: 1;
    border-radius: var(--tl-radius-md);
  }

  .detalhe {
    display: block grid;
    gap: var(--tl-space-xxl);
    min-inline-size: 0;
  }

  .cabecalho {
    display: block grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: end;
    gap: var(--tl-space-xl);
  }

  .capa {
    inline-size: clamp(calc(var(--tl-space-xxxl) * 4), 20vi, var(--tl-size-rail));
    aspect-ratio: 1;
    border-radius: var(--tl-radius-md);
  }

  .linhas {
    display: block grid;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
  }

  .texto-curto {
    inline-size: calc(var(--tl-space-xxxl) * 2 + var(--tl-space-md));
    block-size: var(--tl-space-md);
  }

  .texto-titulo {
    inline-size: min(100%, calc(var(--tl-space-xxxl) * 8));
    block-size: var(--tl-space-xl);
  }

  .texto-medio {
    inline-size: min(100%, calc(var(--tl-space-xxxl) * 5 + var(--tl-space-lg)));
    block-size: var(--tl-space-md);
  }

  .lista {
    display: block grid;
    gap: var(--tl-space-xs);
    min-inline-size: 0;
  }

  .faixa {
    inline-size: 100%;
    block-size: var(--tl-size-track-row);
    border-radius: var(--tl-radius-md);
  }

  .grade {
    display: block grid;
    grid-template-columns: repeat(auto-fill, minmax(calc(var(--tl-space-xxxl) * 4), 1fr));
    gap: var(--tl-space-md);
    min-inline-size: 0;
  }

  @media (prefers-reduced-motion: no-preference) {
    .bloco {
      animation: brilho calc(var(--tl-motion-backdrop) * 2) linear infinite;
    }

    @keyframes brilho {
      from {
        background-position: 200% 0;
      }

      to {
        background-position: -200% 0;
      }
    }
  }
</style>
