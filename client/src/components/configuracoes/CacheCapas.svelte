<script module lang="ts">
  export interface PresetCache {
    id: 'otimizado' | 'compromisso' | 'conforto' | 'personalizado';
    rotulo: string;
    descricao: string;
    gb: number;
  }

  export const PRESETS_CACHE: readonly PresetCache[] = [
    { id: 'otimizado', rotulo: 'Otimizado (1 GB)', descricao: 'Economia máxima de espaço em disco.', gb: 1 },
    { id: 'compromisso', rotulo: 'Compromisso (10 GB)', descricao: 'Equilíbrio recomendado para o dia a dia.', gb: 10 },
    { id: 'conforto', rotulo: 'Conforto (30 GB)', descricao: 'Ideal para coleções grandes e uso offline.', gb: 30 },
    { id: 'personalizado', rotulo: 'Personalizado', descricao: 'Defina manualmente o limite do cache.', gb: 15 },
  ] as const;
</script>

<script lang="ts">
  let presetEscolhido = $state<PresetCache['id']>('compromisso');
  let tamanhoGb = $state(15);
  let limpando = $state(false);
  let espacoOcupado = $state('Calculando...');

  async function limpar(): Promise<void> {
    limpando = true;
    try {
      if (typeof window !== 'undefined' && 'caches' in window) {
        const keys = await window.caches.keys();
        await Promise.all(keys.map((k) => window.caches.delete(k)));
      }
      espacoOcupado = '0 MB';
    } finally {
      limpando = false;
    }
  }
</script>

<section class="grupo" aria-labelledby="cache-capas-titulo">
  <fieldset class="campo-fieldset">
    <legend id="cache-capas-titulo" class="legenda">Armazenamento em disco das capas</legend>
    <p class="descricao-geral">
      Espaço reservado no disco para capas estáticas e animadas.
    </p>

    {#each PRESETS_CACHE as preset (preset.id)}
      <label class="opcao">
        <input
          class="radio"
          type="radio"
          name="preset-cache-capas"
          value={preset.id}
          checked={presetEscolhido === preset.id}
          onchange={() => (presetEscolhido = preset.id)}
        />
        <span class="opcao-texto">
          <span class="opcao-rotulo">{preset.rotulo}</span>
          <span class="opcao-descricao">{preset.descricao}</span>
        </span>
      </label>
    {/each}

    {#if presetEscolhido === 'personalizado'}
      <div class="slider-container">
        <div class="slider-cabecalho">
          <span class="slider-rotulo">Limite personalizado</span>
          <span class="slider-valor">{tamanhoGb} GB</span>
        </div>
        <input
          class="slider"
          type="range"
          min="1"
          max="50"
          step="1"
          bind:value={tamanhoGb}
        />
      </div>
    {/if}

    <div class="linha-limpeza">
      <span class="status-cache">Armazenamento atual: {espacoOcupado}</span>
      <button
        type="button"
        class="botao-limpar"
        onclick={() => void limpar()}
        disabled={limpando}
      >
        {limpando ? 'Limpando...' : 'Limpar cache de capas'}
      </button>
    </div>
  </fieldset>
</section>

<style>
  .grupo {
    display: block grid;
    gap: var(--tl-space-xs);
    margin: 0;
    padding: 0;
    min-inline-size: 0;
  }

  .campo-fieldset {
    display: block grid;
    gap: var(--tl-space-xs);
    margin: 0;
    padding: 0;
    border: 0;
    min-inline-size: 0;
  }

  .legenda {
    margin-block-end: var(--tl-space-xs);
    padding: 0;
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-size-caption);
    font-weight: var(--tl-type-weight-regular);
  }

  .descricao-geral {
    margin: 0;
    margin-block-end: var(--tl-space-xs);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-size-caption);
    line-height: var(--tl-type-body-small-line-height);
  }

  .opcao {
    display: block grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: start;
    gap: var(--tl-space-sm);
    padding-block: var(--tl-space-xs);
    padding-inline: var(--tl-space-sm);
    border-radius: var(--tl-radius-md);
    cursor: pointer;

    &:hover {
      background-color: var(--tl-color-overlay-hover);
    }

    &:has(.radio:checked) {
      background-color: var(--tl-color-overlay-selected);
    }
  }

  .radio {
    margin: 0;
    margin-block-start: var(--tl-space-xxs);
    accent-color: var(--tl-color-accent);

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .opcao-texto {
    display: block grid;
    gap: var(--tl-space-xxs);
  }

  .opcao-rotulo {
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-size-body);
    font-weight: var(--tl-type-weight-medium);
  }

  .opcao-descricao {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-size-caption);
    line-height: var(--tl-type-body-small-line-height);
  }

  .slider-container {
    display: block grid;
    gap: var(--tl-space-xs);
    padding-inline: var(--tl-space-sm);
    padding-block: var(--tl-space-xs);
  }

  .slider-cabecalho {
    display: block flex;
    justify-content: space-between;
    align-items: center;
    font-size: var(--tl-type-size-caption);
    color: var(--tl-color-text-secondary);
  }

  .slider-valor {
    font-weight: var(--tl-type-weight-bold);
    color: var(--tl-color-text-primary);
  }

  .slider {
    inline-size: 100%;
    accent-color: var(--tl-color-accent);
  }

  .linha-limpeza {
    display: block flex;
    justify-content: space-between;
    align-items: center;
    gap: var(--tl-space-md);
    padding-inline: var(--tl-space-sm);
    padding-block-start: var(--tl-space-sm);
  }

  .status-cache {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-size-caption);
  }

  .botao-limpar {
    padding-inline: var(--tl-space-md);
    padding-block: var(--tl-space-xs);
    border-radius: var(--tl-radius-md);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    background-color: var(--tl-color-surface-raised);
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-size-caption);
    cursor: pointer;

    &:hover:not(:disabled) {
      background-color: var(--tl-color-overlay-hover);
    }

    &:disabled {
      opacity: var(--tl-opacity-disabled);
      cursor: not-allowed;
    }
  }
</style>
