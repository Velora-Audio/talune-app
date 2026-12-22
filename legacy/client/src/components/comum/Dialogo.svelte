<script lang="ts">
  import type { Snippet } from 'svelte';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  import Botao from './Botao.svelte';

  interface Propriedades {
    titulo: string;
    descricao?: string | null;
    consequenciaTitulo?: string | null;
    consequenciaTexto?: string | null;
    textoConfirmar?: string | null;
    textoCancelar?: string | null;
    tomConfirmar?: 'perigo' | 'primario';
    aoConfirmar: () => void;
    aoCancelar: () => void;
    children?: Snippet;
  }

  let {
    titulo,
    descricao = null,
    consequenciaTitulo = null,
    consequenciaTexto = null,
    textoConfirmar = null,
    textoCancelar = null,
    tomConfirmar = 'primario',
    aoConfirmar,
    aoCancelar,
    children,
  }: Propriedades = $props();

  const id = $props.id();
  const dicio = $derived(dicionarioAtivo());
  const confirmarTexto = $derived(textoConfirmar ?? t(dicio, 'comum.confirmar'));
  const cancelarTexto = $derived(textoCancelar ?? t(dicio, 'comum.cancelar'));

  let caixa = $state<HTMLDialogElement | null>(null);
  let focoAnterior: HTMLElement | null = null;

  let descricaoVisivel = $derived((descricao?.trim().length ?? 0) > 0);
  let consequenciaTituloVisivel = $derived((consequenciaTitulo?.trim().length ?? 0) > 0);
  let consequenciaTextoVisivel = $derived((consequenciaTexto?.trim().length ?? 0) > 0);
  let consequenciaVisivel = $derived(consequenciaTituloVisivel || consequenciaTextoVisivel);

  function montar(no: HTMLDialogElement) {
    caixa = no;
    focoAnterior = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    if (!no.open) no.showModal();

    return () => {
      caixa = null;
    };
  }

  function devolverFoco() {
    const alvo = focoAnterior;
    focoAnterior = null;
    if (alvo?.isConnected) alvo.focus();
  }

  function encerrar(acao: () => void) {
    caixa?.close();
    devolverFoco();
    acao();
  }
</script>

<dialog
  class="camada"
  aria-labelledby={`${id}-titulo`}
  aria-describedby={descricaoVisivel ? `${id}-descricao` : undefined}
  oncancel={() => encerrar(aoCancelar)}
  onclose={devolverFoco}
  {@attach montar}
>
  <div class="dialogo">
    <h2 class="titulo" id={`${id}-titulo`}>{titulo}</h2>

    {#if descricaoVisivel}
      <p class="descricao" id={`${id}-descricao`}>{descricao}</p>
    {/if}

    {#if consequenciaVisivel}
      <div class="consequencia">
        {#if consequenciaTituloVisivel}
          <p class="consequencia-titulo">{consequenciaTitulo}</p>
        {/if}
        {#if consequenciaTextoVisivel}
          <p class="consequencia-texto">{consequenciaTexto}</p>
        {/if}
      </div>
    {/if}

    {#if children}
      {@render children()}
    {/if}

    <div class="acoes">
      <Botao variante="secundario" autofocus aoClicar={() => encerrar(aoCancelar)}>
        {cancelarTexto}
      </Botao>
      <Botao variante={tomConfirmar} aoClicar={() => encerrar(aoConfirmar)}>
        {confirmarTexto}
      </Botao>
    </div>
  </div>
</dialog>

<style>
  .camada {
    position: fixed;
    inset: 0;
    inline-size: 100%;
    block-size: 100%;
    max-inline-size: none;
    max-block-size: none;
    margin: 0;
    padding: var(--tl-space-lg);
    border: 0;
    background-color: transparent;
    overflow: auto;
    overscroll-behavior: contain;
    z-index: var(--tl-z-dialog);
  }

  .camada[open] {
    display: block grid;
    place-items: safe center;
  }

  .camada::backdrop {
    overflow: hidden;
    overscroll-behavior: contain;
    background-color: var(--tl-color-scrim);
  }

  .dialogo {
    display: block grid;
    gap: var(--tl-space-sm);
    inline-size: 100%;
    max-inline-size: 60ch;
    max-block-size: 100%;
    overflow: auto;
    padding: var(--tl-space-xl);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-lg);
    background-color: var(--tl-color-surface-raised);
    box-shadow: var(--tl-elevation-3);
  }

  .titulo {
    font-size: var(--tl-type-size-heading);
    font-weight: var(--tl-type-weight-semibold);
    line-height: var(--tl-type-heading-line-height);
    letter-spacing: var(--tl-type-heading-tracking);
    color: var(--tl-color-text-primary);
    text-wrap: balance;
  }

  .descricao {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    line-height: var(--tl-type-body-small-line-height);
    text-wrap: pretty;
  }

  .consequencia {
    display: block grid;
    gap: var(--tl-space-xs);
    padding: var(--tl-space-md);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-background);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    line-height: var(--tl-type-body-small-line-height);
    text-wrap: pretty;
  }

  .consequencia-titulo {
    color: var(--tl-color-text-primary);
    font-weight: var(--tl-type-weight-medium);
  }

  .acoes {
    display: block flex;
    justify-content: end;
    gap: var(--tl-space-sm);
    margin-block-start: var(--tl-space-sm);
  }
</style>
