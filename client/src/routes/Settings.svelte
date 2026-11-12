<script module lang="ts">
  import type { ItemConfiguracao } from '../lib/configuracoes/busca';

  export interface SecaoConfiguracao {
    id: string;
    titulo: string;
    itens: readonly string[];
  }

  export const SECOES_CONFIGURACAO: readonly SecaoConfiguracao[] = [
    { id: 'conta', titulo: 'Conta', itens: ['conta'] },
    { id: 'audio', titulo: 'Áudio', itens: ['audio.qualidade', 'audio.saida'] },
    { id: 'capas', titulo: 'Capas', itens: ['capas.animadas'] },
    {
      id: 'aparencia',
      titulo: 'Aparência',
      itens: ['aparencia.transparencia', 'aparencia.accent', 'aparencia.selo', 'aparencia.tocador'],
    },
    { id: 'sobre', titulo: 'Sobre', itens: ['sobre.versao'] },
  ];

  export const ITENS_CONFIGURACAO: readonly ItemConfiguracao[] = [
    {
      id: 'conta',
      titulo: 'Conta',
      descricao: 'Perfil conectado e saída da conta neste aparelho.',
      secao: 'Conta',
      palavras: ['perfil', 'sair', 'logout', 'tidal', 'entrar'],
    },
    {
      id: 'audio.qualidade',
      titulo: 'Qualidade de reprodução',
      descricao: 'Formato de áudio que o engine entrega na reprodução.',
      secao: 'Áudio',
      palavras: ['lossless', 'hi-res', 'qualidade', 'aac', 'flac'],
    },
    {
      id: 'audio.saida',
      titulo: 'Saída de áudio',
      descricao: 'Dispositivo de saída, modo exclusivo, trava de volume e fallback.',
      secao: 'Áudio',
      palavras: ['dispositivo', 'exclusivo', 'speaker', 'fones', 'wasapi', 'fallback', 'volume'],
    },
    {
      id: 'capas.animadas',
      titulo: 'Capas animadas',
      descricao: 'Clipe no cabeçalho do álbum quando disponível.',
      secao: 'Capas',
      palavras: ['capa', 'animada', 'clipe', 'vídeo'],
    },
    {
      id: 'aparencia.transparencia',
      titulo: 'Efeitos de transparência',
      descricao: 'Aplica o material da plataforma (Mica no Windows, Liquid Glass no Apple). Desligado deixa o fundo sólido.',
      secao: 'Aparência',
      palavras: ['transparência', 'mica', 'vidro', 'liquid glass', 'material', 'fundo', 'janela', 'player'],
    },
    {
      id: 'aparencia.accent',
      titulo: 'Accent do sistema',
      descricao: 'Usa a cor de destaque do sistema nos controles selecionados. Desligado mantém sempre o teal do Talune.',
      secao: 'Aparência',
      palavras: ['accent', 'cor', 'destaque', 'sistema', 'teal', 'realce', 'tema'],
    },
    {
      id: 'aparencia.selo',
      titulo: 'Selo de qualidade',
      descricao: 'Mostra o selo de qualidade do áudio no tocador. Desligado esconde o selo.',
      secao: 'Aparência',
      palavras: ['selo', 'qualidade', 'tier', 'lossless', 'hi-res', 'resolução', 'tocador', 'player'],
    },
    {
      id: 'aparencia.tocador',
      titulo: 'Modo do tocador',
      descricao: 'Pill flutuante sobre o conteúdo ou barra compacta no rodapé.',
      secao: 'Aparência',
      palavras: ['tocador', 'player', 'pill', 'barra', 'rodapé', 'modo', 'variante'],
    },
    {
      id: 'sobre.versao',
      titulo: 'Versão',
      descricao: 'Versão do cliente e plataforma em uso.',
      secao: 'Sobre',
      palavras: ['versão', 'app', 'plataforma'],
    },
  ];

  export function secaoDaRota(secao: string | null | undefined): string | null {
    const alvo = secao?.trim() ?? '';
    if (alvo === '') return null;
    const exata = SECOES_CONFIGURACAO.find((item) => item.id === alvo);
    if (exata) return exata.id;
    const raiz = alvo.split('.')[0] ?? '';
    return SECOES_CONFIGURACAO.find((item) => item.id === raiz)?.id ?? null;
  }
</script>

<script lang="ts">
  import { onMount, tick } from 'svelte';
  import DangerAction from '../components/configuracoes/DangerAction.svelte';
  import DeviceList from '../components/configuracoes/DeviceList.svelte';
  import SettingRow from '../components/configuracoes/SettingRow.svelte';
  import SettingSegmented from '../components/configuracoes/SettingSegmented.svelte';
  import SettingToggle from '../components/configuracoes/SettingToggle.svelte';
  import SettingsEmpty from '../components/configuracoes/SettingsEmpty.svelte';
  import SettingsSearch from '../components/configuracoes/SettingsSearch.svelte';
  import SettingsSection from '../components/configuracoes/SettingsSection.svelte';
  import { authLogout, authStatus, clientInfo } from '../lib/ipc/commands';
  import { sessaoAuth } from '../lib/ipc/sessaoAuth.svelte';
  import { preferenciasDeCapa } from '../lib/ipc/preferenciasDeCapa.svelte';
  import type { ClientInfo, PlaybackQuality } from '../lib/ipc/types';
  import { VARIANTES_TOCADOR, modoTocador, type VarianteTocador } from '../lib/ipc/modoTocador.svelte';
  import { opcoesDeQualidade } from '../lib/tocador/qualidades';
  import { motivoVolumeBloqueado } from '../lib/tocador/maquinaVolume';
  import { getTocador } from '../lib/tocador/Tocador.svelte';
  import {
    definirAccentDoSistema,
    definirModoTocador,
    definirSeloDeQualidade,
    definirTransparencia,
  } from '../lib/configuracoes/aparencia';
  import { accentDoSistema, seloDeQualidade } from '../lib/configuracoes/preferenciaLocal.svelte';
  import { idsVisiveis, secaoTemItemVisivel } from '../lib/configuracoes/busca';
  import { saidaAudio } from '../lib/configuracoes/saida.svelte';
  import { textoFallbackSaida } from '../lib/configuracoes/saida';
  import { efeitos } from '../lib/janela/efeitos.svelte';
  import { plataforma } from '../lib/janela/plataforma.svelte';

  const ROTULOS_TOCADOR: Record<VarianteTocador, string> = {
    completa: 'Pill flutuante',
    compacta: 'Barra no rodapé',
  };

  let { params }: { params?: { secao?: string } } = $props();

  const tocador = getTocador();

  let termo = $state('');
  let logada = $state(false);
  let nome = $state<string | null>(null);
  let contaOcupada = $state(false);
  let contaErro = $state<string | null>(null);
  let info = $state<ClientInfo | null>(null);
  let infoErro = $state<string | null>(null);

  const visiveis = $derived(idsVisiveis(ITENS_CONFIGURACAO, termo));
  const semResultado = $derived(visiveis.size === 0);
  const secaoRota = $derived(params?.secao?.trim() ?? '');
  const secaoAtiva = $derived(secaoDaRota(secaoRota) ?? 'conta');
  const secoesVisiveis = $derived(
    SECOES_CONFIGURACAO.filter((secao) => secaoTemItemVisivel(secao.itens, visiveis)),
  );
  const opcoesQualidade = $derived(opcoesDeQualidade(info?.qualities));
  const notaVolume = $derived(
    motivoVolumeBloqueado(true, saidaAudio.volumeTravado, saidaAudio.volumeLockReason),
  );
  const textoFallback = $derived(textoFallbackSaida(saidaAudio.fallback));
  const opcoesTocador = $derived(
    VARIANTES_TOCADOR.map((variante) => ({ valor: variante, rotulo: ROTULOS_TOCADOR[variante] })),
  );
  const semMaterial = $derived(plataforma.material === null);

  onMount(() => {
    const pararSaida = saidaAudio.assinar();
    void saidaAudio.carregarDispositivos();
    void saidaAudio.lerEstado();
    void preferenciasDeCapa.carregar();
    void carregarConta();
    void carregarInfo();
    return pararSaida;
  });

  $effect(() => {
    const alvo = secaoRota;
    if (alvo === '' || typeof document === 'undefined') return;
    void tick().then(() => {
      document.getElementById(alvo)?.scrollIntoView({ block: 'start' });
    });
  });

  async function carregarConta(): Promise<void> {
    contaErro = null;
    try {
      const estado = await authStatus();
      logada = estado.signedIn;
      nome = estado.displayName;
    } catch {
      logada = false;
      contaErro = 'Não foi possível ler o estado da conta.';
    }
  }

  async function carregarInfo(): Promise<void> {
    infoErro = null;
    try {
      info = await clientInfo();
    } catch {
      info = null;
      infoErro = 'Não foi possível ler as informações do cliente.';
    }
  }

  async function sair(): Promise<void> {
    if (contaOcupada) return;
    contaOcupada = true;
    contaErro = null;
    try {
      const estado = await authLogout();
      logada = estado.signedIn;
      nome = estado.displayName;
      if (!estado.signedIn) sessaoAuth.encerrar();
    } catch {
      contaErro = 'Não foi possível sair. Tente novamente.';
    } finally {
      contaOcupada = false;
    }
  }

  function escolherQualidade(valor: string): void {
    void tocador.definirQualidade(valor as PlaybackQuality);
  }

  function alternarCapasAnimadas(ligada: boolean): Promise<boolean> {
    return preferenciasDeCapa.definirAnimadas(ligada);
  }

  function alternarTransparencia(ligada: boolean): void {
    definirTransparencia(ligada);
  }

  function alternarAccentDoSistema(ligado: boolean): void {
    definirAccentDoSistema(ligado);
  }

  function alternarSeloDeQualidade(visivel: boolean): void {
    definirSeloDeQualidade(visivel);
  }

  function escolherModoTocador(valor: string): void {
    definirModoTocador(valor);
  }

  function itensDaSecao(id: string): readonly string[] {
    return SECOES_CONFIGURACAO.find((secao) => secao.id === id)?.itens ?? [];
  }

  function visivel(id: string): boolean {
    return visiveis.has(id);
  }
</script>

<section class="pagina" aria-labelledby="settings-title">
  <h1 id="settings-title" class="tl-visualmente-oculto" data-focus-key="route-settings" tabindex="-1">Configurações</h1>

  <div class="barra-busca">
    <SettingsSearch bind:valor={termo} />
  </div>

  <div class="layout">
    {#if secoesVisiveis.length > 0}
      <nav class="indice" aria-label="Seções de configurações">
        {#each secoesVisiveis as secao (secao.id)}
          <a
            class="indice-item"
            href={`#/settings/${secao.id}`}
            aria-current={secaoAtiva === secao.id ? 'location' : undefined}
          >
            {secao.titulo}
          </a>
        {/each}
      </nav>
    {/if}

    <div class="conteudo">
      {#if semResultado}
        <SettingsEmpty
          titulo="Nenhuma configuração encontrada"
          corpo="Nenhum item casa com a busca. Tente outro termo ou limpe o campo."
          acaoRotulo="Limpar busca"
          aoAcao={() => (termo = '')}
        />
      {:else}
        {#if secaoTemItemVisivel(itensDaSecao('conta'), visiveis)}
          <SettingsSection id="conta" titulo="Conta" descricao="Perfil conectado neste aparelho.">
            <SettingRow
              id="conta"
              titulo="Conta"
              descricao={logada
                ? nome ?? 'Conta conectada ao TIDAL neste aparelho.'
                : 'Nenhuma conta conectada neste aparelho.'}
              erro={contaErro}
            >
              {#if logada}
                <DangerAction
                  rotulo="Sair"
                  titulo="Sair da conta?"
                  descricao="A sessão deste aparelho será encerrada."
                  consequenciaTitulo="O catálogo e a biblioteca continuam locais."
                  consequenciaTexto="Você pode entrar de novo a qualquer momento."
                  textoConfirmar="Sair"
                  desabilitado={contaOcupada}
                  aoConfirmar={sair}
                />
              {:else}
                <a class="link" href="#/auth">Entrar com TIDAL</a>
              {/if}
            </SettingRow>
          </SettingsSection>
        {/if}

        {#if secaoTemItemVisivel(itensDaSecao('audio'), visiveis)}
          <SettingsSection id="audio" titulo="Áudio" descricao="Qualidade entregue pelo engine.">
            {#if visivel('audio.qualidade')}
              <SettingRow
                id="audio.qualidade"
                titulo="Qualidade de reprodução"
                descricao={tocador.qualidadeRotulo
                  ? `Tocando agora em ${tocador.qualidadeRotulo}.`
                  : 'O formato entregue aparece quando a reprodução começa.'}
                erro={tocador.erroQualidade}
                controleLargo
              >
                <SettingSegmented
                  rotulo="Nível de qualidade"
                  opcoes={opcoesQualidade.map((opcao) => ({
                    valor: opcao.valor,
                    rotulo: opcao.rotulo,
                    descricao: opcao.descricao,
                  }))}
                  valor={tocador.qualidadePedida}
                  aoEscolher={escolherQualidade}
                />
              </SettingRow>
            {/if}

            {#if visivel('audio.saida')}
              <SettingRow
                id="audio.saida"
                titulo="Saída de áudio"
                descricao="Dispositivo, modo exclusivo e trava de volume vêm do estado do engine."
                controleLargo
              >
                <div class="saida">
                  <DeviceList
                    rotulo="Dispositivo"
                    dispositivos={saidaAudio.dispositivos}
                    selecionado={saidaAudio.selecionado}
                    carregando={saidaAudio.carregando}
                    erro={saidaAudio.erro}
                    fallback={textoFallback}
                    aoSelecionar={(id) => void saidaAudio.selecionar(id)}
                    aoRecarregar={() => void saidaAudio.carregarDispositivos()}
                  />

                  <SettingToggle
                    rotulo="Modo exclusivo"
                    descricao="Pede a saída exclusiva ao engine. O modo confirmado aparece quando o core responde."
                    marcado={saidaAudio.exclusivo}
                    aoAlternar={(ligado) => saidaAudio.definirExclusivo(ligado)}
                  />

                  {#if notaVolume}
                    <p class="nota-saida" role="status">{notaVolume}</p>
                  {/if}
                </div>
              </SettingRow>
            {/if}
          </SettingsSection>
        {/if}

        {#if secaoTemItemVisivel(itensDaSecao('capas'), visiveis)}
          <SettingsSection id="capas" titulo="Capas" descricao="Arte dos álbuns e playlists.">
            {#if visivel('capas.animadas')}
              <SettingRow
                id="capas.animadas"
                titulo="Capas animadas"
                descricao="Mostra o clipe em qualidade máxima no cabeçalho do álbum quando disponível. O player continua com a capa estática."
                erro={preferenciasDeCapa.erro}
              >
                <SettingToggle
                  rotulo="Mostrar clipes"
                  marcado={preferenciasDeCapa.animadas}
                  aoAlternar={alternarCapasAnimadas}
                />
              </SettingRow>
            {/if}
          </SettingsSection>
        {/if}

        {#if secaoTemItemVisivel(itensDaSecao('aparencia'), visiveis)}
          <SettingsSection id="aparencia" titulo="Aparência" descricao="Preferências visuais deste aparelho.">
            {#if visivel('aparencia.transparencia')}
              <SettingRow
                id="aparencia.transparencia"
                titulo="Efeitos de transparência"
                descricao="Aplica o material da plataforma (Mica no Windows, Liquid Glass no Apple). Desligado deixa o fundo sólido."
                controleLargo
              >
                <div class="aparencia">
                  <SettingToggle
                    rotulo="Efeitos de transparência"
                    marcado={efeitos.ligado}
                    aoAlternar={alternarTransparencia}
                  />
                  {#if semMaterial}
                    <p class="nota-aparencia">Este sistema não oferece material de janela; o fundo fica sólido.</p>
                  {/if}
                </div>
              </SettingRow>
            {/if}

            {#if visivel('aparencia.accent')}
              <SettingRow
                id="aparencia.accent"
                titulo="Accent do sistema"
                descricao="Usa a cor de destaque do sistema nos controles selecionados. Desligado mantém sempre o teal do Talune."
              >
                <SettingToggle
                  rotulo="Accent do sistema"
                  marcado={accentDoSistema.ligado}
                  aoAlternar={alternarAccentDoSistema}
                />
              </SettingRow>
            {/if}

            {#if visivel('aparencia.selo')}
              <SettingRow
                id="aparencia.selo"
                titulo="Selo de qualidade"
                descricao="Mostra o selo de qualidade do áudio no tocador. Desligado esconde o selo."
              >
                <SettingToggle
                  rotulo="Selo de qualidade"
                  marcado={seloDeQualidade.ligado}
                  aoAlternar={alternarSeloDeQualidade}
                />
              </SettingRow>
            {/if}

            {#if visivel('aparencia.tocador')}
              <SettingRow
                id="aparencia.tocador"
                titulo="Modo do tocador"
                descricao="A pill acompanha a rolagem sobre o conteúdo; a barra compacta ocupa o rodapé."
                controleLargo
              >
                <SettingSegmented
                  rotulo="Modo do tocador"
                  opcoes={opcoesTocador}
                  valor={modoTocador.variante}
                  aoEscolher={escolherModoTocador}
                />
              </SettingRow>
            {/if}
          </SettingsSection>
        {/if}

        {#if secaoTemItemVisivel(itensDaSecao('sobre'), visiveis)}
          <SettingsSection id="sobre" titulo="Sobre" descricao="Informações do cliente.">
            <SettingRow
              id="sobre.versao"
              titulo="Versão"
              descricao="Versão do cliente e plataforma em uso."
              disponivel={info === null && infoErro === null ? null : true}
              erro={infoErro}
            >
              {#if info}
                <span class="valor-versao">{info.version} · {info.plataforma}</span>
              {/if}
            </SettingRow>
          </SettingsSection>
        {/if}
      {/if}
    </div>
  </div>
</section>

<style>
  .pagina {
    display: block grid;
    gap: var(--tl-space-lg);
    max-inline-size: var(--tl-size-content-max);
  }


  .barra-busca {
    position: sticky;
    inset-block-start: 0;
    z-index: var(--tl-z-sticky);
    padding-block: var(--tl-space-sm);
    background-color: var(--tl-color-background);
  }

  .layout {
    display: block flex;
    flex-wrap: wrap;
    align-items: start;
    gap: var(--tl-space-xl);
  }

  .indice {
    display: block grid;
    flex: 0 0 12ch;
    gap: var(--tl-space-xxs);
    position: sticky;
    inset-block-start: calc(var(--tl-size-top-bar) + var(--tl-space-lg));
  }

  .indice-item {
    padding-block: var(--tl-space-xs);
    padding-inline: var(--tl-space-sm);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    text-decoration: none;

    &:hover {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &[aria-current='location'] {
      background-color: var(--tl-color-overlay-selected);
      color: var(--tl-color-text-primary);
      font-weight: var(--tl-type-weight-medium);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .conteudo {
    display: block grid;
    flex: 1 1 32ch;
    gap: var(--tl-space-xxl);
    min-inline-size: 0;
    max-inline-size: 50ch;
  }

  .link {
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-medium);
    text-underline-offset: var(--tl-space-xxs);

    &:hover {
      color: var(--tl-color-accent);
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .saida {
    display: block grid;
    gap: var(--tl-space-lg);
    inline-size: 100%;
  }

  .nota-saida {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    line-height: var(--tl-type-caption-line-height);
    text-wrap: pretty;
  }

  .aparencia {
    display: block grid;
    gap: var(--tl-space-md);
    inline-size: 100%;
  }

  .nota-aparencia {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    line-height: var(--tl-type-caption-line-height);
    text-wrap: pretty;
  }

  .valor-versao {
    color: var(--tl-color-text-secondary);
    font-family: var(--tl-font-mono);
    font-size: var(--tl-type-caption-size);
    font-variant-numeric: tabular-nums;
  }
</style>
