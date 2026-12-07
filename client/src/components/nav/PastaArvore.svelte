<script module lang="ts">
  import type { Pasta } from '../../lib/ipc/pastas';

  export type { Pasta };

  export type CargaArrastada =
    | { tipo: 'faixa'; id: string }
    | { tipo: 'playlist'; id: string }
    | { tipo: 'reordem'; id: string };

  export const TIPO_CARGA = 'application/x-talune-carga';

  export function cargaParaTexto(carga: CargaArrastada): string {
    return JSON.stringify(carga);
  }

  export function analisarCargaArrastada(texto: string | null | undefined): CargaArrastada | null {
    if (!texto) return null;
    try {
      const parsed: unknown = JSON.parse(texto);
      if (typeof parsed !== 'object' || parsed === null) return null;
      const { tipo, id } = parsed as Record<string, unknown>;
      if (typeof id !== 'string' || id === '') return null;
      if (tipo === 'faixa' || tipo === 'playlist' || tipo === 'reordem') return { tipo, id };
      return null;
    } catch {
      return null;
    }
  }

  export function idFaixaNumerico(id: string): number | null {
    const numero = Number(id);
    if (!Number.isSafeInteger(numero) || numero <= 0) return null;
    return numero;
  }

  export function rotuloPasta(pasta: Pasta, nomes: Record<string, string>): string[] {
    return pasta.playlistIds.map((id) => nomes[id] ?? id);
  }
</script>

<script lang="ts">
  import Botao from '../comum/Botao.svelte';
  import Esqueleto from '../comum/Esqueleto.svelte';
  import Falha from '../comum/Falha.svelte';
  import Icone from '../Icone.svelte';
  import Vazio from '../comum/Vazio.svelte';
  import { barraLateral } from '../../lib/barraLateral.svelte';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';

  interface Propriedades {
    pastas: Pasta[];
    nomesPlaylists?: Record<string, string>;
    carregando: boolean;
    erro: string | null;
    aoCriar: (nome: string) => void;
    aoApagar: (id: string) => void;
    aoRenomear: (id: string, nome: string) => void;
    aoMoverPlaylist: (playlistId: string, pastaId: string | null) => void;
    aoRecarregar?: (() => void) | null;
  }

  let {
    pastas,
    nomesPlaylists = {},
    carregando,
    erro,
    aoCriar,
    aoApagar,
    aoRenomear,
    aoMoverPlaylist,
    aoRecarregar = null,
  }: Propriedades = $props();

  const dicio = $derived(dicionarioAtivo());

  let criando = $state(false);
  let nomeNovo = $state('');
  let renomeando = $state<string | null>(null);
  let nomeEdicao = $state('');
  let alvo = $state<string | null>(null);

  function aberta(id: string): boolean {
    return barraLateral.pastasAbertas.includes(id);
  }

  function criar(): void {
    const nome = nomeNovo.trim();
    if (nome === '') return;
    nomeNovo = '';
    criando = false;
    aoCriar(nome);
  }

  function renomear(id: string): void {
    const nome = nomeEdicao.trim();
    if (nome === '') return;
    renomeando = null;
    aoRenomear(id, nome);
  }

  function textoDaCarga(evento: DragEvent): string | null {
    const dados = evento.dataTransfer;
    if (!dados) return null;
    const proprio = dados.getData(TIPO_CARGA);
    if (proprio) return proprio;
    try {
      return dados.getData('text/plain') || null;
    } catch {
      return null;
    }
  }

  function aoArrastarSobre(evento: DragEvent, id: string): void {
    evento.preventDefault();
    alvo = id;
  }

  function aoSairAlvo(id: string): void {
    if (alvo === id) alvo = null;
  }

  function aoSoltar(evento: DragEvent, pastaId: string | null): void {
    evento.preventDefault();
    alvo = null;
    const carga = analisarCargaArrastada(textoDaCarga(evento));
    if (carga?.tipo === 'playlist') aoMoverPlaylist(carga.id, pastaId);
  }

  function aoArrastarPlaylist(evento: DragEvent, playlistId: string): void {
    evento.dataTransfer?.setData(TIPO_CARGA, cargaParaTexto({ tipo: 'playlist', id: playlistId }));
    if (evento.dataTransfer) evento.dataTransfer.effectAllowed = 'move';
  }
</script>

<section class="pastas" aria-label={t(dicio, 'pastas.titulo')}>
  <div class="topo">
    <h2 class="titulo">{t(dicio, 'pastas.titulo')}</h2>
    <button
      type="button"
      class="nova"
      aria-expanded={criando}
      onclick={() => {
        criando = !criando;
      }}
    >
      <Icone nome="adicionar" tamanho="pequeno" />
      <span>{t(dicio, 'pastas.criar')}</span>
    </button>
  </div>

  {#if criando}
    <form
      class="form-criar"
      onsubmit={(evento) => {
        evento.preventDefault();
        criar();
      }}
    >
      <label class="rotulo-campo" for="pasta-nome">{t(dicio, 'pastas.nome')}</label>
      <input
        id="pasta-nome"
        class="campo"
        type="text"
        bind:value={nomeNovo}
        autocomplete="off"
      />
      <Botao variante="primario" aoClicar={criar}>{t(dicio, 'pastas.criar')}</Botao>
    </form>
  {/if}

  {#if carregando && pastas.length === 0}
    <Esqueleto variante="lista" rotulo={t(dicio, 'pastas.titulo')} quantidade={3} />
  {:else if erro && pastas.length === 0}
    <Falha mensagem={erro} aoTentarDeNovo={aoRecarregar ?? (() => {})} />
  {:else if pastas.length === 0}
    <Vazio titulo={t(dicio, 'pastas.vazia')} />
  {:else}
    <ul class="lista">
      {#each pastas as pasta (pasta.id)}
        <li
          class="pasta"
          data-alvo={alvo === pasta.id ? '' : undefined}
          ondragover={(evento) => aoArrastarSobre(evento, pasta.id)}
          ondragleave={() => aoSairAlvo(pasta.id)}
          ondrop={(evento) => aoSoltar(evento, pasta.id)}
        >
          <div class="linha-pasta">
            <button
              type="button"
              class="abrir"
              aria-expanded={aberta(pasta.id)}
              onclick={() => barraLateral.alternarPasta(pasta.id)}
            >
              <Icone nome={aberta(pasta.id) ? 'avancar' : 'chevron'} tamanho="pequeno" />
              <span class="nome">{pasta.name}</span>
              <span class="contagem">{pasta.playlistIds.length}</span>
            </button>
            <button
              type="button"
              class="acao"
              aria-label={t(dicio, 'pastas.nome')}
              onclick={() => {
                renomeando = pasta.id;
                nomeEdicao = pasta.name;
              }}
            >
              <Icone nome="menu" tamanho="pequeno" />
            </button>
            <button
              type="button"
              class="acao"
              aria-label={t(dicio, 'pastas.apagar')}
              onclick={() => aoApagar(pasta.id)}
            >
              <Icone nome="fechar" tamanho="pequeno" />
            </button>
          </div>

          {#if renomeando === pasta.id}
            <form
              class="form-criar"
              onsubmit={(evento) => {
                evento.preventDefault();
                renomear(pasta.id);
              }}
            >
              <input
                class="campo"
                type="text"
                bind:value={nomeEdicao}
                aria-label={t(dicio, 'pastas.nome')}
                autocomplete="off"
              />
              <Botao variante="primario" aoClicar={() => renomear(pasta.id)}>
                {t(dicio, 'pastas.criar')}
              </Botao>
            </form>
          {/if}

          {#if aberta(pasta.id)}
            <ul class="playlists">
              {#each rotuloPasta(pasta, nomesPlaylists) as rotulo, indice (pasta.playlistIds[indice])}
                <li
                  class="playlist"
                  draggable="true"
                  ondragstart={(evento) =>
                    aoArrastarPlaylist(evento, pasta.playlistIds[indice] ?? '')}
                >
                  <Icone nome="lista-musica" tamanho="pequeno" />
                  <span>{rotulo}</span>
                </li>
              {/each}
            </ul>
            {#if alvo === pasta.id}
              <p class="dica-alvo" role="status">{t(dicio, 'dnd.soltar-pasta')}</p>
            {/if}
          {/if}
        </li>
      {/each}
      <li
        class="sem-pasta"
        data-alvo={alvo === 'sem-pasta' ? '' : undefined}
        ondragover={(evento) => aoArrastarSobre(evento, 'sem-pasta')}
        ondragleave={() => aoSairAlvo('sem-pasta')}
        ondrop={(evento) => aoSoltar(evento, null)}
      >
        <span>{t(dicio, 'pastas.sem-pasta')}</span>
      </li>
    </ul>
  {/if}
</section>

<style>
  .pastas {
    display: block grid;
    gap: var(--tl-space-sm);
  }

  .topo {
    display: block flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--tl-space-sm);
  }

  .titulo {
    margin: 0;
    padding-inline: var(--tl-space-sm);
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-size-micro);
    font-weight: var(--tl-type-label-weight);
    letter-spacing: var(--tl-type-label-tracking);
    line-height: var(--tl-type-label-line-height);
    text-transform: var(--tl-type-label-transform);
  }

  .nova {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-xs);
    padding-block: var(--tl-space-xs);
    padding-inline: var(--tl-space-sm);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-muted);

    &:hover {
      color: var(--tl-color-text-primary);
    }
  }

  .form-criar {
    display: block grid;
    gap: var(--tl-space-xs);
    padding-inline: var(--tl-space-sm);
  }

  .rotulo-campo {
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-size-micro);
  }

  .campo {
    inline-size: 100%;
    padding-block: var(--tl-space-xs);
    padding-inline: var(--tl-space-sm);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface-raised);
    color: var(--tl-color-text-primary);
  }

  .lista {
    display: block grid;
    gap: var(--tl-space-xxs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .pasta {
    border-radius: var(--tl-radius-md);

    &[data-alvo] {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: calc(var(--tl-size-focus-ring) * -1);
      background-color: var(--tl-color-surface-raised);
    }
  }

  .linha-pasta {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-xxs);
  }

  .abrir {
    display: block flex;
    flex: 1 1 auto;
    align-items: center;
    gap: var(--tl-space-xs);
    min-inline-size: 0;
    padding-block: var(--tl-space-xs);
    padding-inline: var(--tl-space-sm);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-primary);
  }

  .nome {
    flex: 1 1 auto;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .contagem {
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-size-micro);
  }

  .acao {
    display: block flex;
    align-items: center;
    justify-content: center;
    inline-size: var(--tl-size-player-action);
    block-size: var(--tl-size-player-action);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-muted);

    &:hover {
      color: var(--tl-color-text-primary);
    }
  }

  .playlists {
    display: block grid;
    gap: var(--tl-space-xxs);
    margin: 0;
    padding-block: var(--tl-space-xxs);
    padding-inline: 0 0 0 var(--tl-space-lg);
    list-style: none;
  }

  .playlist {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-xs);
    padding-block: var(--tl-space-xs);
    padding-inline: var(--tl-space-sm);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-primary);
    cursor: grab;
  }

  .dica-alvo {
    margin: 0;
    padding-block: var(--tl-space-xs);
    padding-inline: var(--tl-space-sm);
    color: var(--tl-color-focus);
    font-size: var(--tl-type-size-micro);
  }

  .sem-pasta {
    padding-block: var(--tl-space-xs);
    padding-inline: var(--tl-space-sm);
    border: var(--tl-size-hairline) dashed var(--tl-color-border);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-size-micro);

    &[data-alvo] {
      border-style: solid;
      border-color: var(--tl-color-focus);
      color: var(--tl-color-focus);
    }
  }
</style>
