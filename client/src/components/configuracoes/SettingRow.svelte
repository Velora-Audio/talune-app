<script lang="ts">
  import type { Snippet } from 'svelte';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  interface Propriedades {
    id: string;
    titulo: string;
    descricao?: string | null;
    nota?: string | null;
    erro?: string | null;
    disponivel?: boolean | null;
    controleLargo?: boolean;
    children?: Snippet;
  }

  let {
    id,
    titulo,
    descricao = null,
    nota = null,
    erro = null,
    disponivel = true,
    controleLargo = false,
    children,
  }: Propriedades = $props();

  const tituloId = $derived(`${id}-titulo`);
  const descricaoId = $derived(`${id}-descricao`);
  const notaId = $derived(`${id}-nota`);
  const erroId = $derived(`${id}-erro`);
  const dicio = $derived(dicionarioAtivo());
  const notaPadrao = $derived(t(dicio, 'ajustes.indisponivel'));

  const descritoPor = $derived(
    [descricao ? descricaoId : null, disponivel === false && nota ? notaId : null, erro ? erroId : null]
      .filter((valor): valor is string => valor !== null)
      .join(' ') || undefined,
  );

  const semResultado = $derived(disponivel === null);
</script>

<div
  class="linha"
  {id}
  role="group"
  aria-labelledby={tituloId}
  aria-describedby={descritoPor}
  aria-busy={semResultado}
  data-largo={controleLargo ? '' : undefined}
>
  <div class="texto">
    <h3 class="titulo" id={tituloId}>{titulo}</h3>
    {#if descricao}
      <p class="descricao" id={descricaoId}>{descricao}</p>
    {/if}
  </div>

  {#if semResultado}
    <div class="esqueleto" aria-hidden="true">
      <span class="bloco"></span>
      <span class="bloco bloco-curto"></span>
    </div>
  {:else if disponivel === false}
    <p class="nota" id={notaId}>{nota ?? notaPadrao}</p>
  {:else if children}
    <div class="controle">
      {@render children()}
    </div>
  {/if}

  {#if erro}
    <p class="erro" id={erroId} role="alert">{erro}</p>
  {/if}
</div>

<style>
  .linha {
    display: block grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--tl-space-md);
    min-inline-size: 0;

    &[data-largo] {
      grid-template-columns: minmax(0, 1fr);
      align-items: start;
    }

    &:focus-within {
      border-radius: var(--tl-radius-md);
    }
  }

  .texto {
    display: block grid;
    gap: var(--tl-space-xxs);
    min-inline-size: 0;
  }

  .titulo {
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    line-height: var(--tl-type-body-small-line-height);
    text-wrap: pretty;
  }

  .descricao,
  .nota {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    line-height: var(--tl-type-caption-line-height);
    text-wrap: pretty;
  }

  .controle {
    display: block flex;
    align-items: center;
    justify-content: end;
    gap: var(--tl-space-sm);
    justify-self: end;
    min-inline-size: 0;
  }

  .linha[data-largo] .controle {
    justify-content: start;
    justify-self: stretch;
  }

  .esqueleto {
    display: block grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--tl-space-xs);
    inline-size: calc(var(--tl-space-xxl) + var(--tl-space-xl));
  }

  .bloco {
    block-size: var(--tl-space-sm);
    border-radius: var(--tl-radius-sm);
    background-color: var(--tl-color-surface-raised);
  }

  .bloco-curto {
    inline-size: 60%;
  }

  .erro {
    grid-column: 1 / -1;
    color: var(--tl-color-danger);
    font-size: var(--tl-type-caption-size);
    line-height: var(--tl-type-caption-line-height);
    text-wrap: pretty;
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
