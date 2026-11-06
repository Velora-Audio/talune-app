<script lang="ts">
  import Icone from '../Icone.svelte';

  let historico = $state<string[]>([]);
  let indiceAtual = $state(0);
  let inicializado = false;

  $effect(() => {
    const rota = typeof location !== 'undefined' ? location.hash || '#/' : '';

    if (!inicializado) {
      historico = [rota];
      indiceAtual = 0;
      inicializado = true;
    }

    const aoTrocarHash = () => {
      const novaRota = location.hash || '#/';
      if (novaRota === historico[indiceAtual]) return;

      if (indiceAtual + 1 < historico.length && historico[indiceAtual + 1] === novaRota) {
        indiceAtual += 1;
      } else if (indiceAtual - 1 >= 0 && historico[indiceAtual - 1] === novaRota) {
        indiceAtual -= 1;
      } else {
        historico = [...historico.slice(0, indiceAtual + 1), novaRota];
        indiceAtual = historico.length - 1;
      }
    };

    window.addEventListener('hashchange', aoTrocarHash);
    return () => window.removeEventListener('hashchange', aoTrocarHash);
  });

  const podeVoltar = $derived(indiceAtual > 0);
  const podeAvancar = $derived(indiceAtual < historico.length - 1);

  function voltar(): void {
    if (!podeVoltar) return;
    const destino = historico[indiceAtual - 1];
    if (destino !== undefined) {
      indiceAtual -= 1;
      location.hash = destino;
    }
  }

  function avancar(): void {
    if (!podeAvancar) return;
    const destino = historico[indiceAtual + 1];
    if (destino !== undefined) {
      indiceAtual += 1;
      location.hash = destino;
    }
  }
</script>

<div class="historico">
  <button
    type="button"
    class="controle"
    aria-label="Voltar"
    disabled={!podeVoltar}
    onclick={voltar}
  >
    <Icone nome="voltar" />
  </button>
  <button
    type="button"
    class="controle"
    aria-label="Avançar"
    disabled={!podeAvancar}
    onclick={avancar}
  >
    <Icone nome="avancar" />
  </button>
</div>

<style>
  .historico {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-none);
  }

  .controle {
    display: inline flex;
    align-items: center;
    justify-content: center;
    inline-size: calc(
      var(--tl-size-explore-chip) - var(--tl-space-sm) - var(--tl-size-hairline) -
        var(--tl-size-hairline)
    );
    block-size: calc(
      var(--tl-size-explore-chip) - var(--tl-space-sm) - var(--tl-size-hairline) -
        var(--tl-size-hairline)
    );
    border-radius: var(--tl-radius-pill);
    color: var(--tl-color-text-secondary);
    transition:
      background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
      color var(--tl-motion-fast) var(--tl-motion-easing-standard);

    &:hover:not(:disabled) {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:disabled {
      color: var(--tl-color-disabled-text);
      opacity: var(--tl-opacity-disabled);
      cursor: not-allowed;
      pointer-events: none;
    }
  }
</style>
