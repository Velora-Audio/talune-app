<script lang="ts">
  import { onMount } from 'svelte';
  import { alternarMaximizar, fechar, minimizar, observarMaximizada } from '../../lib/janela/controles';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  let maximizada = $state(false);
  const dicio = $derived(dicionarioAtivo());
  const rotuloMaximizar = $derived(
    maximizada ? t(dicio, 'janela.restaurar') : t(dicio, 'janela.maximizar'),
  );

  onMount(() => {
    let parar: (() => void) | null = null;
    let ativo = true;
    void observarMaximizada((valor) => {
      maximizada = valor;
    })
      .then((desinscrever) => {
        if (ativo) parar = desinscrever;
        else desinscrever();
      })
      .catch(() => undefined);
    return () => {
      ativo = false;
      parar?.();
    };
  });
</script>

<div class="controles" role="group" aria-label={t(dicio, 'janela.controles')}>
  <button
    type="button"
    class="botao"
    data-focus-key="janela-minimizar"
    aria-label={t(dicio, 'janela.minimizar')}
    title={t(dicio, 'janela.minimizar')}
    onclick={() => void minimizar()}
  >
    <span class="glifo" aria-hidden="true">&#xE921;</span>
  </button>
  <button
    type="button"
    class="botao"
    data-focus-key="janela-maximizar"
    aria-label={rotuloMaximizar}
    title={rotuloMaximizar}
    onclick={() => void alternarMaximizar()}
  >
    <span class="glifo" aria-hidden="true">{maximizada ? '\uE923' : '\uE922'}</span>
  </button>
  <button
    type="button"
    class="botao fechar"
    data-focus-key="janela-fechar"
    aria-label={t(dicio, 'janela.fechar')}
    title={t(dicio, 'janela.fechar')}
    onclick={() => void fechar()}
  >
    <span class="glifo" aria-hidden="true">&#xE8BB;</span>
  </button>
</div>

<style>
  .controles {
    grid-column: 3;
    display: block flex;
    align-items: center;
    justify-content: end;
    block-size: 100%;
  }

  .botao {
    display: block flex;
    align-items: center;
    justify-content: center;
    inline-size: calc(var(--tl-space-xxxl) - var(--tl-space-xxs));
    block-size: 100%;
    color: var(--tl-color-text-primary);

    &:hover {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:active {
      background-color: var(--tl-color-overlay-pressed);
    }
  }

  .glifo {
    font-family: 'Segoe Fluent Icons', 'Segoe MDL2 Assets', sans-serif;
    font-size: calc(var(--tl-space-sm) + var(--tl-space-xxs));
    line-height: 1;
  }

  .fechar {
    &:hover {
      background-color: var(--tl-color-danger);
      color: var(--tl-color-background);
    }

    &:active {
      background-color: color-mix(in oklab, var(--tl-color-danger) 80%, var(--tl-color-background));
      color: var(--tl-color-background);
    }
  }
</style>
