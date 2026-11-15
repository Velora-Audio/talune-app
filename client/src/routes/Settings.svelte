<script module lang="ts">
  import type { ItemConfiguracao } from '../lib/configuracoes/busca';

  export interface SecaoConfiguracao {
    id: string;
    titulo: string;
    itens: readonly string[];
  }

  export const SECOES_CONFIGURACAO: readonly SecaoConfiguracao[] = [
    { id: 'conta', titulo: 'Conta', itens: ['conta'] },
    { id: 'audio', titulo: 'Áudio', itens: ['audio.qualidade', 'audio.saida', 'audio.exclusivo'] },
    {
      id: 'aparencia',
      titulo: 'Aparência',
      itens: [
        'aparencia.transparencia',
        'aparencia.accent',
        'aparencia.selo',
        'aparencia.tocador',
        'capas.animadas',
      ],
    },
    { id: 'idioma', titulo: 'Idioma', itens: ['idioma.preferencia'] },
    { id: 'janela', titulo: 'Janela', itens: ['janela.fechar'] },
    { id: 'integracoes', titulo: 'Integrações', itens: ['scrobble.lastfm'] },
    { id: 'sobre', titulo: 'Sobre', itens: ['sobre.versao', 'sobre.atualizacao'] },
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
      descricao: 'Dispositivo de saída, trava de volume e fallback.',
      secao: 'Áudio',
      palavras: ['dispositivo', 'speaker', 'fones', 'wasapi', 'fallback', 'volume'],
    },
    {
      id: 'audio.exclusivo',
      titulo: 'Modo exclusivo',
      descricao: 'Pede a saída exclusiva ao engine.',
      secao: 'Áudio',
      palavras: ['exclusivo', 'wasapi', 'bit-perfect', 'saída'],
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
      id: 'capas.animadas',
      titulo: 'Capas animadas',
      descricao: 'Clipe no cabeçalho do álbum quando disponível.',
      secao: 'Aparência',
      palavras: ['capa', 'animada', 'clipe', 'vídeo'],
    },
    {
      id: 'idioma.preferencia',
      titulo: 'Idioma',
      descricao: 'Idioma da interface neste aparelho.',
      secao: 'Idioma',
      palavras: ['idioma', 'language', 'português', 'english', 'español', 'sistema'],
    },
    {
      id: 'janela.fechar',
      titulo: 'Fechar continua tocando',
      descricao: 'Ao fechar a janela, o app continua tocando em segundo plano no Windows e no Linux.',
      secao: 'Janela',
      palavras: ['fechar', 'segundo plano', 'background', 'janela', 'ocultar', 'continuar', 'tocando'],
    },
    {
      id: 'scrobble.lastfm',
      titulo: 'Last.fm',
      descricao: 'Registra as faixas tocadas na conta do Last.fm.',
      secao: 'Integrações',
      palavras: ['last.fm', 'lastfm', 'scrobble', 'integração', 'registro', 'faixas'],
    },
    {
      id: 'sobre.versao',
      titulo: 'Versão',
      descricao: 'Versão do cliente e plataforma em uso.',
      secao: 'Sobre',
      palavras: ['versão', 'app', 'plataforma'],
    },
    {
      id: 'sobre.atualizacao',
      titulo: 'Atualização',
      descricao: 'Baixa a versão nova; instalar e reiniciar pedem o seu toque.',
      secao: 'Sobre',
      palavras: ['atualização', 'update', 'versão', 'download', 'instalar', 'reiniciar'],
    },
  ];

  const SECOES_RENOMEADAS: Readonly<Record<string, string>> = { capas: 'aparencia' };

  export function secaoDaRota(secao: string | null | undefined): string | null {
    const alvo = secao?.trim() ?? '';
    if (alvo === '') return null;
    const exata = SECOES_CONFIGURACAO.find((item) => item.id === alvo);
    if (exata) return exata.id;
    const porItem = SECOES_CONFIGURACAO.find((item) => item.itens.includes(alvo));
    if (porItem) return porItem.id;
    const raiz = alvo.split('.')[0] ?? '';
    const resolvida = SECOES_RENOMEADAS[raiz] ?? raiz;
    return SECOES_CONFIGURACAO.find((item) => item.id === resolvida)?.id ?? null;
  }
</script>

<script lang="ts">
  import { onMount, tick } from 'svelte';
  import DangerAction from '../components/configuracoes/DangerAction.svelte';
  import Botao from '../components/comum/Botao.svelte';  import DeviceList from '../components/configuracoes/DeviceList.svelte';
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
  import { VARIANTES_TOCADOR, modoTocador } from '../lib/ipc/modoTocador.svelte';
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
  import {
    definirPreferenciaIdioma,
    lerPreferenciaIdioma,
    OPCOES_IDIOMA,
  } from '../lib/configuracoes/idioma';
  import { dicionarioAtivo, t } from '../lib/i18n/index';
  import { scrobble } from '../lib/ipc/scrobble.svelte';
  import { atualizador } from '../lib/ipc/atualizador.svelte';
  import { fecharContinuaTocando } from '../lib/configuracoes/fecharContinuaTocando.svelte';
  import { saidaAudio } from '../lib/configuracoes/saida.svelte';
  import { textoFallbackSaida } from '../lib/configuracoes/saida';
  import { efeitos } from '../lib/janela/efeitos.svelte';
  import { plataforma } from '../lib/janela/plataforma.svelte';

  let { params }: { params?: { secao?: string } } = $props();

  const tocador = getTocador();

  let termo = $state('');
  let preferenciaIdioma = $state(lerPreferenciaIdioma());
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
  const dicio = $derived(dicionarioAtivo());
  const opcoesIdioma = $derived(
    OPCOES_IDIOMA.map((opcao) => ({
      valor: opcao,
      rotulo: opcao === 'sistema' ? t(dicio, 'idioma.sistema') : nomeNativoDoIdioma(opcao),
    })),
  );
  const opcoesTocador = $derived(
    VARIANTES_TOCADOR.map((variante) => ({
      valor: variante,
      rotulo: t(dicio, `ajustes.aparencia.tocador.${variante}`),
    })),
  );
  const semMaterial = $derived(plataforma.material === null);
  const textoScrobblePendentes = $derived(
    scrobble.pendentes === null
      ? null
      : t(dicio, scrobble.pendentes === 1 ? 'ajustes.scrobble.pendentes.um' : 'ajustes.scrobble.pendentes.outros', {
          total: String(scrobble.pendentes),
        }),
  );
  const descricaoScrobble = $derived(
    [
      scrobble.conectado && scrobble.usuario
        ? t(dicio, 'ajustes.scrobble.conectado', { nome: scrobble.usuario })
        : t(dicio, 'ajustes.scrobble.desconectado'),
      textoScrobblePendentes,
    ]
      .filter((parte): parte is string => parte !== null)
      .join(' '),
  );

  onMount(() => {
    const pararSaida = saidaAudio.assinar();
    atualizador.assinar();
    void saidaAudio.carregarDispositivos();
    void saidaAudio.lerEstado();
    void preferenciasDeCapa.carregar();
    void scrobble.carregar().catch(() => undefined);
    void fecharContinuaTocando.sincronizar();
    void atualizador.carregar();
    void carregarConta();
    void carregarInfo();
    return () => {
      atualizador.parar();
      pararSaida();
    };
  });

  $effect(() => {
    if (tocador.faixaId === '') return;
    if (!scrobble.conectado || !scrobble.disponivel) return;
    void scrobble.atualizarStatus();
  });

  $effect(() => {
    const alvo = secaoRota;
    if (alvo === '' || typeof document === 'undefined') return;
    void tick().then(() => {
      const destino = document.getElementById(alvo) ?? document.getElementById(secaoAtiva);
      destino?.scrollIntoView({ block: 'start' });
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
      contaErro = t(dicio, 'ajustes.conta.erro');
    }
  }

  async function carregarInfo(): Promise<void> {
    infoErro = null;
    try {
      info = await clientInfo();
    } catch {
      info = null;
      infoErro = t(dicio, 'ajustes.info.erro');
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
      contaErro = t(dicio, 'ajustes.sair.erro');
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

  function alternarScrobble(ligada: boolean): Promise<boolean> {
    return scrobble.definirHabilitado(ligada);
  }

  const textoAtualizacao = $derived.by(() => {
    switch (atualizador.fase) {
      case 'verificando':
        return t(dicio, 'ajustes.atualizacao.verificando');
      case 'disponivel':
        return t(dicio, 'ajustes.atualizacao.disponivel', { versao: atualizador.versao ?? '' });
      case 'baixando':
        return t(dicio, 'ajustes.atualizacao.baixando', {
          versao: atualizador.versao ?? '',
          progresso: String(atualizador.progresso ?? 0),
        });
      case 'pronto':
        return t(dicio, 'ajustes.atualizacao.pronto', { versao: atualizador.versao ?? '' });
      case 'reiniciar':
        return t(dicio, 'ajustes.atualizacao.reiniciarTexto', { versao: atualizador.versao ?? '' });
      case 'atualizado':
        return t(dicio, 'ajustes.atualizacao.atualizado');
      case 'erro':
        return t(dicio, 'ajustes.atualizacao.erro');
      default:
        return t(dicio, 'ajustes.atualizacao.ocioso');
    }
  });

  const erroAtualizacao = $derived(atualizador.fase === 'erro' ? t(dicio, 'ajustes.atualizacao.erro') : null);
  const podeVerificar = $derived(
    atualizador.fase !== 'verificando' && atualizador.fase !== 'baixando' && !atualizador.ocupado,
  );

  function verificarAtualizacao(): void {
    void atualizador.verificar();
  }

  function baixarAtualizacao(): void {
    void atualizador.baixarInstalar();
  }

  function instalarAtualizacao(): void {
    void atualizador.instalarAgora();
  }

  function reiniciarAtualizacao(): void {
    void atualizador.reiniciarAgora();
  }

  function adiarAtualizacao(): void {
    void atualizador.adiar();
  }

  function alternarAtualizacaoAutomatica(ligada: boolean): Promise<boolean> {
    return atualizador.definirAutomatico(ligada);
  }
  function conectarScrobble(): void {
    void scrobble.conectar();
  }

  function concluirScrobble(): void {
    void scrobble.concluir();
  }

  function desconectarScrobble(): void {
    void scrobble.desconectar();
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

  function alternarFecharContinua(ligada: boolean): Promise<boolean> {
    return fecharContinuaTocando.definir(ligada);
  }

  function nomeNativoDoIdioma(opcao: string): string {
    if (opcao === 'en') return 'English';
    if (opcao === 'es') return 'Español';
    return 'Português (Brasil)';
  }

  function escolherIdioma(valor: string): void {
    definirPreferenciaIdioma(valor);
    preferenciaIdioma = lerPreferenciaIdioma();
  }

  function itensDaSecao(id: string): readonly string[] {
    return SECOES_CONFIGURACAO.find((secao) => secao.id === id)?.itens ?? [];
  }

  function visivel(id: string): boolean {
    return visiveis.has(id);
  }
</script>

<section class="pagina" aria-labelledby="settings-title">
  <h1 id="settings-title" class="tl-visualmente-oculto" data-focus-key="route-settings" tabindex="-1">{t(dicio, 'ajustes.titulo')}</h1>

  <div class="barra-busca">
    <SettingsSearch bind:valor={termo} />
  </div>

  <div class="layout">
    {#if secoesVisiveis.length > 0}
      <nav class="indice" aria-label={t(dicio, 'ajustes.nav')}>
        {#each secoesVisiveis as secao (secao.id)}
          <a
            class="indice-item"
            href={`#/settings/${secao.id}`}
            aria-current={secaoAtiva === secao.id ? 'location' : undefined}
          >
            {t(dicio, `ajustes.secao.${secao.id}`)}
          </a>
        {/each}
      </nav>
    {/if}

    <div class="conteudo">
      {#if semResultado}
        <SettingsEmpty
          titulo={t(dicio, 'ajustes.vazio.titulo')}
          corpo={t(dicio, 'ajustes.vazio.corpo')}
          acaoRotulo={t(dicio, 'ajustes.vazio.acao')}
          aoAcao={() => (termo = '')}
        />
      {:else}
        {#if secaoTemItemVisivel(itensDaSecao('conta'), visiveis)}
          <SettingsSection id="conta" titulo={t(dicio, 'conta')} descricao={t(dicio, 'ajustes.conta.perfil')}>
            <SettingRow
              id="conta"
              titulo={t(dicio, 'conta')}
              descricao={logada
                ? (nome ?? t(dicio, 'ajustes.conta.conectada'))
                : t(dicio, 'ajustes.conta.desconectada')}
              erro={contaErro}
            >
              {#if logada}
                <DangerAction
                  rotulo={t(dicio, 'sair')}
                  titulo={t(dicio, 'ajustes.sair.titulo')}
                  descricao={t(dicio, 'ajustes.sair.descricao')}
                  consequenciaTitulo={t(dicio, 'ajustes.sair.consequencia.titulo')}
                  consequenciaTexto={t(dicio, 'ajustes.sair.consequencia.texto')}
                  textoConfirmar={t(dicio, 'sair')}
                  desabilitado={contaOcupada}
                  aoConfirmar={sair}
                />
              {:else}
                <a class="link" href="#/auth">{t(dicio, 'entrar-tidal')}</a>
              {/if}
            </SettingRow>
          </SettingsSection>
        {/if}

        {#if secaoTemItemVisivel(itensDaSecao('audio'), visiveis)}
          <SettingsSection id="audio" titulo={t(dicio, 'audio')} descricao={t(dicio, 'ajustes.audio.secao')}>
            {#if visivel('audio.qualidade')}
              <SettingRow
                id="audio.qualidade"
                titulo={t(dicio, 'ajustes.audio.qualidade.titulo')}
                descricao={tocador.qualidadeRotulo
                  ? t(dicio, 'ajustes.audio.qualidade.tocando', { rotulo: tocador.qualidadeRotulo })
                  : t(dicio, 'ajustes.audio.qualidade.pendente')}
                erro={tocador.erroQualidade}
                controleLargo
              >
                <SettingSegmented
                  rotulo={t(dicio, 'ajustes.audio.nivel')}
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
                titulo={t(dicio, 'ajustes.audio.saida.titulo')}
                descricao={t(dicio, 'ajustes.audio.saida.descricao')}
                controleLargo
              >
                <div class="bloco">
                  <DeviceList
                    rotulo={t(dicio, 'ajustes.audio.dispositivo')}
                    dispositivos={saidaAudio.dispositivos}
                    selecionado={saidaAudio.selecionado}
                    carregando={saidaAudio.carregando}
                    erro={saidaAudio.erro}
                    fallback={textoFallback}
                    aoSelecionar={(id) => void saidaAudio.selecionar(id)}
                    aoRecarregar={() => void saidaAudio.carregarDispositivos()}
                  />

                  {#if notaVolume}
                    <p class="nota" role="status">{notaVolume}</p>
                  {/if}
                </div>
              </SettingRow>
            {/if}

            {#if visivel('audio.exclusivo')}
              <SettingRow
                id="audio.exclusivo"
                titulo={t(dicio, 'ajustes.audio.exclusivo.titulo')}
                descricao={t(dicio, 'ajustes.audio.exclusivo.descricao')}
              >
                <SettingToggle
                  rotulo={t(dicio, 'ajustes.audio.exclusivo.titulo')}
                  marcado={saidaAudio.exclusivo}
                  aoAlternar={(ligado) => saidaAudio.definirExclusivo(ligado)}
                />
              </SettingRow>
            {/if}
          </SettingsSection>
        {/if}

        {#if secaoTemItemVisivel(itensDaSecao('aparencia'), visiveis)}
          <SettingsSection id="aparencia" titulo={t(dicio, 'aparencia')} descricao={t(dicio, 'ajustes.aparencia.secao')}>
            {#if visivel('aparencia.transparencia')}
              <SettingRow
                id="aparencia.transparencia"
                titulo={t(dicio, 'ajustes.aparencia.transparencia.titulo')}
                descricao={t(dicio, 'ajustes.aparencia.transparencia.descricao')}
                controleLargo
              >
                <div class="bloco">
                  <SettingToggle
                    rotulo={t(dicio, 'ajustes.aparencia.transparencia.titulo')}
                    marcado={efeitos.ligado}
                    aoAlternar={alternarTransparencia}
                  />
                  {#if semMaterial}
                    <p class="nota">{t(dicio, 'ajustes.aparencia.sem.material')}</p>
                  {/if}
                </div>
              </SettingRow>
            {/if}

            {#if visivel('aparencia.accent')}
              <SettingRow
                id="aparencia.accent"
                titulo={t(dicio, 'ajustes.aparencia.accent.titulo')}
                descricao={t(dicio, 'ajustes.aparencia.accent.descricao')}
              >
                <SettingToggle
                  rotulo={t(dicio, 'ajustes.aparencia.accent.titulo')}
                  marcado={accentDoSistema.ligado}
                  aoAlternar={alternarAccentDoSistema}
                />
              </SettingRow>
            {/if}

            {#if visivel('aparencia.selo')}
              <SettingRow
                id="aparencia.selo"
                titulo={t(dicio, 'ajustes.aparencia.selo.titulo')}
                descricao={t(dicio, 'ajustes.aparencia.selo.descricao')}
              >
                <SettingToggle
                  rotulo={t(dicio, 'ajustes.aparencia.selo.titulo')}
                  marcado={seloDeQualidade.ligado}
                  aoAlternar={alternarSeloDeQualidade}
                />
              </SettingRow>
            {/if}

            {#if visivel('aparencia.tocador')}
              <SettingRow
                id="aparencia.tocador"
                titulo={t(dicio, 'ajustes.aparencia.tocador.titulo')}
                descricao={t(dicio, 'ajustes.aparencia.tocador.descricao')}
                controleLargo
              >
                <SettingSegmented
                  rotulo={t(dicio, 'ajustes.aparencia.tocador.titulo')}
                  opcoes={opcoesTocador}
                  valor={modoTocador.variante}
                  aoEscolher={escolherModoTocador}
                />
              </SettingRow>
            {/if}

            {#if visivel('capas.animadas')}
              <SettingRow
                id="capas.animadas"
                titulo={t(dicio, 'ajustes.capas.animadas.titulo')}
                descricao={t(dicio, 'ajustes.capas.animadas.descricao')}
                erro={preferenciasDeCapa.erro}
              >
                <SettingToggle
                  rotulo={t(dicio, 'ajustes.capas.clipes')}
                  marcado={preferenciasDeCapa.animadas}
                  aoAlternar={alternarCapasAnimadas}
                />
              </SettingRow>
            {/if}
          </SettingsSection>
        {/if}

        {#if secaoTemItemVisivel(itensDaSecao('idioma'), visiveis)}
          <SettingsSection id="idioma" titulo={t(dicio, 'idioma')}>
            {#if visivel('idioma.preferencia')}
              <SettingRow
                id="idioma.preferencia"
                titulo={t(dicio, 'idioma')}
                descricao={t(dicio, 'idioma.descricao')}
                controleLargo
              >
                <SettingSegmented
                  rotulo={t(dicio, 'idioma')}
                  opcoes={opcoesIdioma}
                  valor={preferenciaIdioma}
                  aoEscolher={escolherIdioma}
                />
              </SettingRow>
            {/if}
          </SettingsSection>
        {/if}

        {#if secaoTemItemVisivel(itensDaSecao('janela'), visiveis)}
          <SettingsSection id="janela" titulo={t(dicio, 'ajustes.secao.janela')} descricao={t(dicio, 'ajustes.janela.secao')}>
            {#if visivel('janela.fechar')}
              <SettingRow
                id="janela.fechar"
                titulo={t(dicio, 'ajustes.janela.fechar.titulo')}
                descricao={t(dicio, 'ajustes.janela.fechar.descricao')}
                erro={fecharContinuaTocando.erro ? t(dicio, 'ajustes.janela.fechar.erro') : null}
              >
                <SettingToggle
                  rotulo={t(dicio, 'ajustes.janela.fechar.titulo')}
                  marcado={fecharContinuaTocando.ligado}
                  aoAlternar={alternarFecharContinua}
                />
              </SettingRow>
            {/if}
          </SettingsSection>
        {/if}

        {#if scrobble.disponivel && secaoTemItemVisivel(itensDaSecao('integracoes'), visiveis)}
          <SettingsSection id="integracoes" titulo={t(dicio, 'ajustes.secao.integracoes')} descricao={t(dicio, 'ajustes.scrobble.secao')}>
            {#if visivel('scrobble.lastfm')}
              <SettingRow
                id="scrobble.lastfm"
                titulo={t(dicio, 'ajustes.scrobble.titulo')}
                descricao={descricaoScrobble}
                erro={scrobble.erro}
                controleLargo
              >
                <div class="bloco">
                  <SettingToggle
                    rotulo={t(dicio, 'ajustes.scrobble.ligar')}
                    marcado={scrobble.habilitado}
                    aoAlternar={alternarScrobble}
                  />
                  {#if scrobble.conectado && tocador.faixaId !== ''}
                    <p class="nota" role="status">
                      {t(dicio, 'ajustes.scrobble.ouvindo.titulo')}:
                      {tocador.foto?.titulo ?? t(dicio, 'carregando')}
                      {#if tocador.foto?.artista}
                        · {tocador.foto.artista}
                      {/if}
                      {#if !tocador.tocando}
                        · {t(dicio, 'ajustes.scrobble.ouvindo.pausado')}
                      {/if}
                    </p>
                  {/if}
                  {#if scrobble.conectado}
                    <Botao variante="secundario" desabilitado={scrobble.ocupado} aoClicar={desconectarScrobble}>
                      {t(dicio, 'ajustes.scrobble.desconectar')}
                    </Botao>
                  {:else if scrobble.aguardando}
                    <p class="nota" role="status">{t(dicio, 'ajustes.scrobble.aguardando')}</p>
                    <Botao variante="primario" desabilitado={scrobble.ocupado} aoClicar={concluirScrobble}>
                      {t(dicio, 'ajustes.scrobble.jaAutorizei')}
                    </Botao>
                  {:else}
                    <Botao variante="primario" desabilitado={scrobble.ocupado} aoClicar={conectarScrobble}>
                      {t(dicio, 'ajustes.scrobble.conectar')}
                    </Botao>
                  {/if}
                </div>
              </SettingRow>
            {/if}
          </SettingsSection>
        {/if}

        {#if secaoTemItemVisivel(itensDaSecao('sobre'), visiveis)}
          <SettingsSection id="sobre" titulo={t(dicio, 'sobre')} descricao={t(dicio, 'ajustes.sobre.secao')}>
            <SettingRow
              id="sobre.versao"
              titulo={t(dicio, 'ajustes.sobre.versao.titulo')}
              descricao={t(dicio, 'ajustes.sobre.versao.descricao')}
              disponivel={info === null && infoErro === null ? null : true}
              erro={infoErro}
            >
              {#if info}
                <span class="valor-versao">{info.version} · {info.plataforma}</span>
              {/if}
            </SettingRow>
            {#if visivel('sobre.atualizacao')}
              <SettingRow
                id="sobre.atualizacao"
                titulo={t(dicio, 'ajustes.sobre.atualizacao.titulo')}
                descricao={t(dicio, 'ajustes.sobre.atualizacao.descricao')}
                erro={erroAtualizacao}
                controleLargo
              >
                <div class="bloco">
                  <SettingToggle
                    rotulo={t(dicio, 'ajustes.atualizacao.auto.titulo')}
                    marcado={atualizador.automatico}
                    aoAlternar={alternarAtualizacaoAutomatica}
                  />
                  <p class="nota" role="status">{textoAtualizacao}</p>
                  {#if atualizador.fase === 'baixando' && atualizador.progresso !== null}
                    <progress value={atualizador.progresso} max="100">{atualizador.progresso}%</progress>
                  {/if}
                  {#if atualizador.fase === 'disponivel'}
                    <Botao variante="primario" desabilitado={atualizador.ocupado} aoClicar={baixarAtualizacao}>
                      {t(dicio, 'ajustes.atualizacao.baixar')}
                    </Botao>
                    <Botao variante="secundario" desabilitado={atualizador.ocupado} aoClicar={adiarAtualizacao}>
                      {t(dicio, 'ajustes.atualizacao.adiar')}
                    </Botao>
                  {:else if atualizador.fase === 'pronto'}
                    <Botao variante="primario" desabilitado={atualizador.ocupado} aoClicar={instalarAtualizacao}>
                      {t(dicio, 'ajustes.atualizacao.instalar')}
                    </Botao>
                    <Botao variante="secundario" desabilitado={atualizador.ocupado} aoClicar={adiarAtualizacao}>
                      {t(dicio, 'ajustes.atualizacao.adiar')}
                    </Botao>
                  {:else if atualizador.fase === 'reiniciar'}
                    <Botao variante="primario" desabilitado={atualizador.ocupado} aoClicar={reiniciarAtualizacao}>
                      {t(dicio, 'ajustes.atualizacao.reiniciar')}
                    </Botao>
                  {:else}
                    <Botao variante="secundario" desabilitado={!podeVerificar} aoClicar={verificarAtualizacao}>
                      {t(dicio, 'ajustes.atualizacao.verificar')}
                    </Botao>
                  {/if}
                </div>
              </SettingRow>
            {/if}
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

  .bloco {
    display: block grid;
    gap: var(--tl-space-md);
    inline-size: 100%;
  }

  .nota {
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
