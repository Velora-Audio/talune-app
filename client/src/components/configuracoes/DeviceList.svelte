<script lang="ts">
  import type { DeviceSummary } from '../../lib/ipc/types';
  import Botao from '../comum/Botao.svelte';
  import SettingsEmpty from './SettingsEmpty.svelte';
  import SettingsSkeleton from './SettingsSkeleton.svelte';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  interface Propriedades {
    rotulo: string;
    dispositivos: readonly DeviceSummary[] | null;
    selecionado: string | null;
    carregando?: boolean;
    erro?: string | null;
    fallback?: string | null;
    desabilitado?: boolean;
    aoSelecionar: (id: string) => void | Promise<void>;
    aoRecarregar: () => void | Promise<void>;
  }

  let {
    rotulo,
    dispositivos,
    selecionado,
    carregando = false,
    erro = null,
    fallback = null,
    desabilitado = false,
    aoSelecionar,
    aoRecarregar,
  }: Propriedades = $props();

  const id = $props.id();
  const dicio = $derived(dicionarioAtivo());
  const recarregarRotulo = $derived(
    carregando ? t(dicio, 'ajustes.saida.recarregando') : t(dicio, 'ajustes.saida.recarregar'),
  );
  const esqueletoRotulo = $derived(t(dicio, 'ajustes.saida.carregando'));
  const campoRotulo = $derived(t(dicio, 'ajustes.saida.campo'));
  const escolhaVazia = $derived(t(dicio, 'ajustes.saida.escolha'));
  const sufixoPadrao = $derived(t(dicio, 'ajustes.saida.padrao'));
  const vaziaTitulo = $derived(t(dicio, 'ajustes.saida.vazia-titulo'));
  const vaziaCorpo = $derived(t(dicio, 'ajustes.saida.vazia-corpo'));

  function trocar(evento: Event): void {
    const alvo = evento.currentTarget as HTMLSelectElement;
    const escolhido = alvo.value;
    if (escolhido === '') return;
    void aoSelecionar(escolhido);
  }
</script>

<div class="saida" role="group" aria-labelledby={`${id}-rotulo`}>
  <div class="cabecalho">
    <span class="rotulo" id={`${id}-rotulo`}>{rotulo}</span>
    <Botao variante="secundario" desabilitado={carregando || desabilitado} aoClicar={() => void aoRecarregar()}>
      {recarregarRotulo}
    </Botao>
  </div>

  {#if dispositivos === null && !erro}
    <SettingsSkeleton linhas={2} rotulo={esqueletoRotulo} />
  {:else if erro}
    <div class="estado" role="alert">
      <p class="texto">{erro}</p>
      <Botao variante="secundario" aoClicar={() => void aoRecarregar()}>{t(dicio, 'tentar-de-novo')}</Botao>
    </div>
  {:else if dispositivos !== null && dispositivos.length === 0}
    <SettingsEmpty
      titulo={vaziaTitulo}
      corpo={vaziaCorpo}
      acaoRotulo={t(dicio, 'ajustes.saida.recarregar')}
      aoAcao={() => void aoRecarregar()}
    />
  {:else}
    <label class="campo" for={`${id}-dispositivo`}>
      <span class="tl-visualmente-oculto">{campoRotulo}</span>
      <select
        class="escolha"
        id={`${id}-dispositivo`}
        value={selecionado ?? ''}
        disabled={desabilitado || carregando || dispositivos === null}
        onchange={trocar}
      >
        {#if selecionado === null}
          <option value="" disabled>{escolhaVazia}</option>
        {/if}
        {#each dispositivos ?? [] as dispositivo (dispositivo.id)}
          <option value={dispositivo.id}>
            {dispositivo.name}{dispositivo.isDefault ? sufixoPadrao : ''}
          </option>
        {/each}
      </select>
    </label>
  {/if}

  {#if fallback}
    <p class="fallback" role="status">{fallback}</p>
  {/if}
</div>

<style>
  .saida {
    display: block grid;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
  }

  .cabecalho {
    display: block flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--tl-space-sm);
  }

  .rotulo {
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    line-height: var(--tl-type-body-small-line-height);
  }

  .campo {
    display: block grid;
    gap: var(--tl-space-xs);
  }

  .escolha {
    min-block-size: var(--tl-size-control-height-desktop);
    padding-inline: var(--tl-space-sm);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface-raised);
    color: var(--tl-color-text-primary);
    font: inherit;

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }

    &:disabled {
      opacity: var(--tl-opacity-disabled);
      cursor: not-allowed;
    }
  }

  .estado {
    display: block grid;
    justify-items: start;
    gap: var(--tl-space-sm);
    padding: var(--tl-space-md);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface-raised);
  }

  .texto,
  .fallback {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    line-height: var(--tl-type-caption-line-height);
    text-wrap: pretty;
  }

  @media (pointer: coarse) {
    .escolha {
      min-block-size: var(--tl-size-control-height-mobile);
    }
  }
</style>
