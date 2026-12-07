<script module lang="ts">
  import { mensagemDoErro } from '../lib/ipc/falha';
  import type { UploadLancamento } from '../lib/ipc/types';

  export function descreverErroUploads(erro: unknown): string {
    return mensagemDoErro(erro, 'Não foi possível carregar os envios.');
  }

  export function rotuloLancamento(item: UploadLancamento): string {
    return `${item.title} — ${item.artistName} (${item.tracks} faixas)`;
  }

  export interface Pendencia {
    chave: string;
    tipo: 'release' | 'faixa';
    titulo: string;
    artistaId: string;
    releaseId: string | null;
    erro: string | null;
  }

  export function chavePendencia(
    tipo: 'release' | 'faixa',
    titulo: string,
    artistaId: string,
    releaseId: string | null = null,
  ): string {
    return `${tipo}:${releaseId ?? ''}:${artistaId.trim()}:${titulo.trim().toLowerCase()}`;
  }

  // Retry nunca enfileira de novo: a chave dedupica a fila.
  export function juntarFila(fila: readonly Pendencia[], nova: Pendencia): Pendencia[] {
    if (fila.some((pendente) => pendente.chave === nova.chave)) return [...fila];
    return [...fila, nova];
  }

  export function validarRelease(titulo: string, artistaId: string): boolean {
    return titulo.trim() !== '' && artistaId.trim() !== '';
  }

  export function validarFaixa(titulo: string, releaseId: string, artistaId: string): boolean {
    return titulo.trim() !== '' && releaseId.trim() !== '' && artistaId.trim() !== '';
  }
</script>

<script lang="ts">
  import { onMount } from 'svelte';
  import Botao from '../components/comum/Botao.svelte';
  import Dialogo from '../components/comum/Dialogo.svelte';
  import Esqueleto from '../components/comum/Esqueleto.svelte';
  import Falha from '../components/comum/Falha.svelte';
  import Vazio from '../components/comum/Vazio.svelte';
  import { dicionarioAtivo, t } from '../lib/i18n/index';
  import { uploadsDeleteRelease, uploadsList } from '../lib/ipc/commands';
  import { uploadsCriarFaixa, uploadsCriarRelease } from '../lib/ipc/uploadsCriar';

  const dicio = $derived(dicionarioAtivo());

  let itens = $state<UploadLancamento[]>([]);
  let carregando = $state(true);
  let erro = $state<string | null>(null);
  let dialogo = $state<'organize' | 'release' | 'faixa' | null>(null);
  let tituloNovo = $state('');
  let artistaNovo = $state('');
  let releaseNovo = $state('');
  let criando = $state(false);
  let erroCriar = $state<string | null>(null);
  let fila = $state<Pendencia[]>([]);

  async function carregar(): Promise<void> {
    carregando = true;
    erro = null;
    try {
      const pagina = await uploadsList();
      itens = pagina.items;
    } catch (falha) {
      erro = descreverErroUploads(falha);
    } finally {
      carregando = false;
    }
  }

  async function apagar(id: string): Promise<void> {
    try {
      await uploadsDeleteRelease(id);
      itens = itens.filter((item) => item.id !== id);
    } catch (falha) {
      erro = descreverErroUploads(falha);
    }
  }

  function abrirOrganize(): void {
    erroCriar = null;
    dialogo = 'organize';
  }

  function escolher(tipo: 'release' | 'faixa'): void {
    tituloNovo = '';
    artistaNovo = '';
    releaseNovo = itens[0]?.id ?? '';
    erroCriar = null;
    dialogo = tipo;
  }

  function fecharDialogo(): void {
    dialogo = null;
    erroCriar = null;
  }

  function pendenciaDoForm(tipo: 'release' | 'faixa'): Pendencia | null {
    const titulo = tituloNovo.trim();
    const artistaId = artistaNovo.trim();
    const releaseId = tipo === 'faixa' ? releaseNovo.trim() : null;
    const valida =
      tipo === 'release'
        ? validarRelease(titulo, artistaId)
        : validarFaixa(titulo, releaseId ?? '', artistaId);
    if (!valida) return null;
    return {
      chave: chavePendencia(tipo, titulo, artistaId, releaseId),
      tipo,
      titulo,
      artistaId,
      releaseId,
      erro: null,
    };
  }

  async function criarPendencia(pendente: Pendencia): Promise<boolean> {
    try {
      if (pendente.tipo === 'release') {
        await uploadsCriarRelease(pendente.titulo, pendente.artistaId);
      } else {
        await uploadsCriarFaixa(pendente.titulo, pendente.releaseId ?? '', pendente.artistaId);
      }
      fila = fila.filter((candidata) => candidata.chave !== pendente.chave);
      return true;
    } catch {
      fila = fila.map((candidata) =>
        candidata.chave === pendente.chave
          ? { ...candidata, erro: t(dicio, 'uploads.criar.erro') }
          : candidata,
      );
      return false;
    }
  }

  async function processarFila(): Promise<void> {
    if (criando) return;
    criando = true;
    try {
      for (const pendente of fila) {
        if (await criarPendencia(pendente)) await carregar();
      }
    } finally {
      criando = false;
    }
  }

  async function confirmarDialogo(tipo: 'release' | 'faixa'): Promise<void> {
    const pendente = pendenciaDoForm(tipo);
    if (!pendente || criando) return;
    fila = juntarFila(fila, pendente);
    erroCriar = null;
    await processarFila();
    const restante = fila.find((candidata) => candidata.chave === pendente.chave);
    if (!restante) fecharDialogo();
    else erroCriar = restante.erro ?? t(dicio, 'uploads.criar.erro');
  }

  onMount(carregar);
</script>

<section class="uploads">
  <div class="topo">
    <h1>Envios</h1>
    <Botao aoClicar={abrirOrganize}>{t(dicio, 'uploads.criar.pilula')}</Botao>
  </div>

  {#if fila.length > 0}
    <ul class="fila" aria-label={t(dicio, 'uploads.criar.pilula')}>
      {#each fila as pendente (pendente.chave)}
        <li class="pendencia">
          <span class="pendencia-titulo">{pendente.titulo}</span>
          {#if pendente.erro}
            <span class="pendencia-erro" role="alert">{pendente.erro}</span>
          {/if}
          <Botao desabilitado={criando} aoClicar={() => void processarFila()}>
            {t(dicio, 'uploads.criar.confirmar')}
          </Botao>
        </li>
      {/each}
    </ul>
  {/if}

  {#if dialogo === 'organize'}
    <div class="organize" role="dialog" aria-label={t(dicio, 'uploads.criar.pilula')}>
      <Botao aoClicar={() => escolher('release')}>{t(dicio, 'uploads.criar.release.titulo')}</Botao>
      <Botao aoClicar={() => escolher('faixa')}>{t(dicio, 'uploads.criar.faixa.titulo')}</Botao>
      <Botao variante="secundario" aoClicar={fecharDialogo}>
        {t(dicio, 'uploads.criar.cancelar')}
      </Botao>
    </div>
  {:else if dialogo === 'release' || dialogo === 'faixa'}
    <Dialogo
      titulo={t(dicio, dialogo === 'release' ? 'uploads.criar.release.titulo' : 'uploads.criar.faixa.titulo')}
      textoConfirmar={t(dicio, 'uploads.criar.confirmar')}
      textoCancelar={t(dicio, 'uploads.criar.cancelar')}
      aoConfirmar={() => {
        if (dialogo === 'release' || dialogo === 'faixa') void confirmarDialogo(dialogo);
      }}
      aoCancelar={fecharDialogo}
    >
      <div class="form">
        <label class="rotulo" for="upload-titulo">{t(dicio, 'uploads.criar.campo.titulo')}</label>
        <input
          id="upload-titulo"
          class="campo"
          type="text"
          bind:value={tituloNovo}
          disabled={criando}
          autocomplete="off"
        />
        {#if dialogo === 'faixa'}
          <label class="rotulo" for="upload-release">{t(dicio, 'uploads.criar.campo.release')}</label>
          <select id="upload-release" class="campo" bind:value={releaseNovo} disabled={criando}>
            {#each itens as item (item.id)}
              <option value={item.id}>{item.title}</option>
            {/each}
          </select>
        {/if}
        <label class="rotulo" for="upload-artista">{t(dicio, 'uploads.criar.campo.artista')}</label>
        <input
          id="upload-artista"
          class="campo"
          type="text"
          bind:value={artistaNovo}
          disabled={criando}
          autocomplete="off"
        />
        {#if erroCriar}
          <p class="erro" role="alert">{erroCriar}</p>
        {/if}
      </div>
    </Dialogo>
  {/if}

  {#if carregando}
    <Esqueleto rotulo="Carregando" />
  {:else if erro}
    <Falha mensagem={erro} />
  {:else if itens.length === 0}
    <Vazio titulo="Nenhum envio ainda" />
  {:else}
    <ul>
      {#each itens as item}
        <li>
          <span>{rotuloLancamento(item)}</span>
          <Botao aoClicar={() => void apagar(item.id)}>Apagar</Botao>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .uploads {
    display: block grid;
    gap: var(--tl-space-md);
    padding-block: var(--tl-space-page);
    padding-inline: var(--tl-space-page);
  }

  .topo {
    display: block flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--tl-space-md);
  }

  ul {
    display: block grid;
    gap: var(--tl-space-md);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: block flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--tl-space-md);
  }

  .fila {
    display: block grid;
    gap: var(--tl-space-xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .pendencia {
    display: block flex;
    align-items: center;
    gap: var(--tl-space-sm);
    padding-block: var(--tl-space-xs);
    padding-inline: var(--tl-space-sm);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface-raised);
  }

  .pendencia-titulo {
    flex: 1 1 auto;
    min-inline-size: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--tl-color-text-primary);
  }

  .pendencia-erro {
    color: var(--tl-color-danger);
    font-size: var(--tl-type-size-micro);
  }

  .organize {
    display: block flex;
    flex-wrap: wrap;
    gap: var(--tl-space-sm);
    padding-block: var(--tl-space-md);
    padding-inline: var(--tl-space-md);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-md);
  }

  .form {
    display: block grid;
    gap: var(--tl-space-xs);
  }

  .rotulo {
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

  .erro {
    margin: 0;
    color: var(--tl-color-danger);
    font-size: var(--tl-type-caption-size);
  }
</style>
