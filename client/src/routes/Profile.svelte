<script module lang="ts">
  import type { ContaInfo, LibraryItem, LibraryStats } from '../lib/ipc/types';

  export interface PerfilInicial {
    conta: ContaInfo;
    stats: LibraryStats;
    playlists: LibraryItem[];
  }
</script>

<script lang="ts">
  import { onMount } from 'svelte';
  import Esqueleto from '../components/comum/Esqueleto.svelte';
  import Falha from '../components/comum/Falha.svelte';
  import Vazio from '../components/comum/Vazio.svelte';
  import { dicionarioAtivo, t } from '../lib/i18n/index';
  import { iniciaisDe } from '../lib/iniciais';
  import { contaGet, libraryPlaylists, libraryStats } from '../lib/ipc/commands';

  let { inicial = null }: { inicial?: PerfilInicial | null } = $props();

  let remota = $state<PerfilInicial | null>(null);
  let erro = $state(false);

  const dicio = $derived(dicionarioAtivo());
  const conta = $derived(inicial?.conta ?? remota?.conta ?? null);
  const stats = $derived(inicial?.stats ?? remota?.stats ?? null);
  const playlists = $derived(inicial?.playlists ?? remota?.playlists ?? null);
  const carregando = $derived(inicial === null && remota === null && !erro);
  const nome = $derived(conta?.displayName?.trim() || t(dicio, 'profile.sem-nome'));

  onMount(() => {
    if (inicial !== null) return;
    void carregar();
  });

  async function carregar(): Promise<void> {
    erro = false;
    try {
      const [contaAtual, statsAtual, playlistsAtuais] = await Promise.all([
        contaGet(),
        libraryStats(),
        libraryPlaylists(),
      ]);
      remota = { conta: contaAtual, stats: statsAtual, playlists: playlistsAtuais };
    } catch {
      remota = null;
      erro = true;
    }
  }
</script>

<section class="pagina" aria-labelledby="profile-title">
  <h1 id="profile-title" class="tl-visualmente-oculto" data-focus-key="route-profile" tabindex="-1">
    {t(dicio, 'profile.titulo')}
  </h1>

  {#if carregando && conta === null}
    <Esqueleto rotulo={t(dicio, 'profile.esqueleto')} variante="lista" quantidade={3} />
  {:else if erro && conta === null}
    <Falha mensagem={t(dicio, 'profile.erro')} aoTentarDeNovo={() => void carregar()} />
  {:else}
    <header class="heroi">
      <div class="foto" aria-hidden="true">{iniciaisDe(conta?.displayName)}</div>
      <h2 class="nome">{nome}</h2>
      <dl class="contagens">
        <div class="contagem">
          <dt>{t(dicio, 'profile.seguidores')}</dt>
          <dd>—</dd>
        </div>
        <div class="contagem">
          <dt>{t(dicio, 'profile.seguindo')}</dt>
          <dd>{stats?.artists ?? '—'}</dd>
        </div>
      </dl>
    </header>

    <section class="playlists" aria-label={t(dicio, 'profile.playlists')}>
      <h2 class="secao-titulo">{t(dicio, 'profile.playlists')}</h2>
      {#if playlists === null || playlists.length === 0}
        <Vazio titulo={t(dicio, 'profile.vazia.titulo')} corpo={t(dicio, 'profile.vazia.corpo')} glifo="musica" />
      {:else}
        <ol class="lista">
          {#each playlists as item (item.id)}
            <li>
              <a class="item" href={`#/detail/${encodeURIComponent(item.id)}?tipo=playlist`}>
                <span class="item-titulo">{item.title}</span>
                {#if item.subtitle}
                  <span class="item-subtitulo">{item.subtitle}</span>
                {/if}
              </a>
            </li>
          {/each}
        </ol>
      {/if}
    </section>
  {/if}
</section>

<style>
  .pagina {
    display: block grid;
    gap: var(--tl-space-xl);
    max-inline-size: var(--tl-size-content-max);
  }

  .heroi {
    display: block grid;
    gap: var(--tl-space-md);
    justify-items: center;
    text-align: center;
  }

  .foto {
    display: block grid;
    place-items: center;
    inline-size: 240px; /* token-pendente: foto do perfil 240px pedida no plano de telas */
    block-size: 240px; /* token-pendente: foto do perfil 240px pedida no plano de telas */
    border-radius: var(--tl-radius-pill);
    background-color: var(--tl-color-surface-raised);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-display-size);
    font-weight: var(--tl-type-display-weight);
  }

  .nome {
    margin: var(--tl-space-none);
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-title-size);
    font-weight: var(--tl-type-title-weight);
    line-height: var(--tl-type-title-line-height);
    letter-spacing: var(--tl-type-title-tracking);
    text-wrap: balance;
  }

  .contagens {
    display: block flex;
    gap: var(--tl-space-xl);
    margin: var(--tl-space-none);
  }

  .contagem {
    display: block grid;
    gap: var(--tl-space-xxs);

    dt {
      color: var(--tl-color-text-secondary);
      font-size: var(--tl-type-caption-size);
    }

    dd {
      margin: var(--tl-space-none);
      color: var(--tl-color-text-primary);
      font-family: var(--tl-type-numeric-font);
      font-size: var(--tl-type-numeric-size);
      font-variant-numeric: var(--tl-type-numeric-variant);
    }
  }

  .playlists {
    display: block grid;
    gap: var(--tl-space-md);
  }

  .secao-titulo {
    margin: var(--tl-space-none);
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-heading-size);
    font-weight: var(--tl-type-heading-weight);
  }

  .lista {
    display: block grid;
    gap: var(--tl-space-xs);
    margin: var(--tl-space-none);
    padding: var(--tl-space-none);
    list-style: none;
  }

  .item {
    display: block grid;
    gap: var(--tl-space-xxs);
    padding-block: var(--tl-space-sm);
    padding-inline: var(--tl-space-md);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-primary);
    text-decoration: none;

    &:hover {
      background-color: var(--tl-color-overlay-hover);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .item-titulo {
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
  }

  .item-subtitulo {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
  }

  @media (width <= 720px) { /* token-pendente: limiar 720px do plano de telas */
    .foto {
      inline-size: 160px; /* token-pendente: foto do perfil 160px pedida no plano de telas */
      block-size: 160px; /* token-pendente: foto do perfil 160px pedida no plano de telas */
    }
  }
</style>
