<script lang="ts">
  import Icone from '../Icone.svelte';
  import { push, router } from 'svelte-spa-router';
  import { escopoValido } from '../../lib/busca/escopoBusca.svelte';
  import { buscasRecentes } from '../../lib/busca/buscasRecentes.svelte';
  import { rotaDaSugestao, sugestoes } from '../../lib/busca/sugestoes.svelte';
  import { sessaoAuth } from '../../lib/ipc/sessaoAuth.svelte';
  import type { CatalogSuggestion } from '../../lib/ipc/types';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  const termo = $derived(new URLSearchParams(router.querystring ?? '').get('q') ?? '');
  const escopo = $derived(escopoValido(new URLSearchParams(router.querystring ?? '').get('escopo')));
  const dicio = $derived(dicionarioAtivo());
  const placeholder = $derived(
    escopo === 'library' ? t(dicio, 'nav.busca.biblioteca') : t(dicio, 'nav.busca.catalogo'),
  );
  const rotuloBusca = $derived(t(dicio, 'nav.busca.rotulo'));
  const rotuloRecentes = $derived(t(dicio, 'nav.busca.recentes'));
  const rotuloSugestoes = $derived(t(dicio, 'nav.busca.sugestoes'));
  const recentes = $derived(buscasRecentes.termos);
  const listaId = 'campo-busca-recentes';
  const listaSugestoesId = 'campo-busca-sugestoes';
  const controleId = $derived(
    [
      recentes.length > 0 ? listaId : null,
      sugestoes.itens.length > 0 ? listaSugestoesId : null,
    ]
      .filter((id): id is string => id !== null)
      .join(' ') || undefined,
  );

  let focado = $state(false);
  let aberto = $state(false);
  let rascunho = $state('');
  const texto = $derived(focado ? rascunho : termo);

  $effect(() => {
    void sessaoAuth.nome;
    buscasRecentes.sincronizar();
  });

  function destinoBusca(texto: string): string {
    const limpo = texto.trim();
    const parametros = new URLSearchParams();
    if (limpo !== '') parametros.set('q', limpo);
    if (escopo === 'library') parametros.set('escopo', 'library');
    const consulta = parametros.toString();
    return consulta === '' ? '/search' : `/search?${consulta}`;
  }

  function focar(evento: KeyboardEvent): void {
    if (evento.key !== '/' || evento.metaKey || evento.ctrlKey || evento.altKey) return;
    const alvo = evento.target;
    if (
      alvo instanceof HTMLElement &&
      alvo.closest('input, textarea, select, [contenteditable="true"]')
    ) {
      return;
    }
    evento.preventDefault();
    document.getElementById('campo-busca')?.focus();
  }

  function irParaBusca(evento: SubmitEvent): void {
    evento.preventDefault();
    buscasRecentes.registrar(texto);
    aberto = false;
    sugestoes.limpar();
    void push(destinoBusca(texto));
  }

  function escolher(recente: string): void {
    rascunho = recente;
    buscasRecentes.registrar(recente);
    aberto = false;
    sugestoes.limpar();
    void push(destinoBusca(recente));
    document.getElementById('campo-busca')?.blur();
  }

  function escolherSugestao(sugestao: CatalogSuggestion): void {
    aberto = false;
    sugestoes.limpar();
    void push(rotaDaSugestao(sugestao));
    document.getElementById('campo-busca')?.blur();
  }

  function digitar(evento: Event): void {
    const alvo = evento.currentTarget;
    if (!(alvo instanceof HTMLInputElement)) return;
    rascunho = alvo.value;
    sugestoes.procurar(rascunho);
  }

  function aoFocar(): void {
    if (focado) return;
    rascunho = termo;
    focado = true;
    buscasRecentes.sincronizar();
    aberto = true;
  }

  function aoSairDoCampo(evento: FocusEvent): void {
    const atual = evento.currentTarget;
    const destino = evento.relatedTarget;
    if (atual instanceof HTMLElement && destino instanceof Node && atual.contains(destino)) return;
    aberto = false;
    focado = false;
    sugestoes.limpar();
  }

  function aoTeclarEntrada(evento: KeyboardEvent): void {
    if (evento.key === 'Escape') {
      aberto = false;
      sugestoes.limpar();
      document.getElementById('campo-busca')?.blur();
    }
  }
</script>

<svelte:window onkeydown={focar} />

{#snippet atalho()}
  <kbd class="atalho" aria-hidden="true">/</kbd>
{/snippet}

<div class="involucro" onfocusout={aoSairDoCampo}>
  <form class="campo" role="search" onsubmit={irParaBusca}>
    <Icone nome="buscar" />
    <input
      id="campo-busca"
      data-focus-key="busca-campo"
      class="entrada"
      type="search"
      placeholder={placeholder}
      aria-label={rotuloBusca}
      aria-controls={aberto ? controleId : undefined}
      autocomplete="off"
      value={texto}
      oninput={digitar}
      onfocus={aoFocar}
      onkeydown={aoTeclarEntrada}
    />
    {@render atalho()}
  </form>

  {#if aberto && sugestoes.itens.length > 0}
    <div class="recentes" role="listbox" aria-label={rotuloSugestoes} id={listaSugestoesId}>
      <p class="recentes-titulo" aria-hidden="true">{rotuloSugestoes}</p>
      <ul class="recentes-lista">
        {#each sugestoes.itens as sugestao (`${sugestao.kind}:${sugestao.id}`)}
          <li>
            <button
              type="button"
              role="option"
              aria-selected="false"
              onclick={() => escolherSugestao(sugestao)}
            >
              <Icone nome="buscar" tamanho="pequeno" />
              <span class="recente-termo">{sugestao.title}</span>
              {#if sugestao.subtitle.trim() !== ''}
                <span class="sugestao-subtitulo">{sugestao.subtitle}</span>
              {/if}
            </button>
          </li>
        {/each}
      </ul>
    </div>
  {/if}

  {#if aberto && recentes.length > 0}
    <div class="recentes" role="listbox" aria-label={rotuloRecentes} id={listaId}>
      <p class="recentes-titulo" aria-hidden="true">{rotuloRecentes}</p>
      <ul class="recentes-lista">
        {#each recentes as recente (recente)}
          <li>
            <button type="button" role="option" aria-selected="false" onclick={() => escolher(recente)}>
              <Icone nome="buscar" tamanho="pequeno" />
              <span class="recente-termo">{recente}</span>
            </button>
          </li>
        {/each}
      </ul>
    </div>
  {/if}
</div>

<style>
  .involucro {
    position: relative;
    inline-size: 20rem; /* token-pendente: largura do campo de busca, pedir token ao talune-design */
    max-inline-size: 100%;
    min-inline-size: 0;
  }

  .campo {
    container: campo-busca / inline-size;
    display: block grid;
    grid-template-columns: calc(var(--tl-space-lg) + var(--tl-space-xxs)) minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--tl-space-sm);
    min-inline-size: 0;
    inline-size: 100%;
    max-inline-size: 100%;
    min-block-size: var(--tl-size-explore-chip);
    block-size: var(--tl-size-explore-chip);
    box-sizing: border-box;
    padding-inline: var(--tl-space-md) var(--tl-space-xs);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-pill);
    background: color-mix(in oklab, var(--tl-color-surface) 84%, var(--tl-color-background));
    box-shadow: var(--tl-elevation-2);
    color: var(--tl-color-text-muted);
    transition:
      border-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
      background-color var(--tl-motion-fast) var(--tl-motion-easing-standard);

    &:focus-within {
      border-color: var(--tl-color-focus);
      color: var(--tl-color-text-primary);
    }
  }

  .entrada {
    min-inline-size: 0;
    border: 0;
    background: transparent;
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
    outline: none;

    &::placeholder {
      color: var(--tl-color-text-secondary);
    }
  }

  .atalho {
    padding-inline: var(--tl-space-xs);
    padding-block: var(--tl-size-hairline);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-sm);
    font-family: var(--tl-font-mono);
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-caption-size);
    text-wrap: pretty;
  }

  .recentes {
    position: absolute;
    inset-block-start: calc(100% + var(--tl-space-xs));
    inset-inline: 0;
    z-index: var(--tl-z-dialog);
    display: block grid;
    gap: var(--tl-space-xs);
    padding: var(--tl-space-sm);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface-overlay);
    box-shadow: var(--tl-elevation-3);
  }

  .recentes-titulo {
    margin: 0;
    padding-inline: var(--tl-space-sm);
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-caption-size);
  }

  .recentes-lista {
    display: block grid;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .recentes-lista button {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-sm);
    inline-size: 100%;
    padding-block: var(--tl-space-xs);
    padding-inline: var(--tl-space-sm);
    border-radius: var(--tl-radius-sm);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    text-align: start;

    &:hover,
    &:focus-visible {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-offset) * -1);
    }
  }

  .recente-termo {
    min-inline-size: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .sugestao-subtitulo {
    min-inline-size: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-caption-size);
  }
</style>
