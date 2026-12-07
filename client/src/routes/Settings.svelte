<script module lang="ts">
  import type { ItemConfiguracao } from '../lib/configuracoes/busca';
  import type { Dicionario } from '../lib/i18n/dicionario';
  import { t as traduzir } from '../lib/i18n/dicionario';
  import type { Idioma } from '../lib/i18n/idioma.svelte';

  export interface SecaoConfiguracao {
    id: string;
    itens: readonly string[];
  }

  export interface ItemCatalogoConfiguracao {
    id: string;
    chaveTitulo: string;
    chavesDescricao: readonly string[];
    secao: string;
    palavras: Readonly<Record<Idioma, readonly string[]>>;
  }

  export const SECOES_CONFIGURACAO: readonly SecaoConfiguracao[] = [
    { id: 'conta', itens: ['conta'] },
    { id: 'audio', itens: ['audio.qualidade', 'audio.saida', 'audio.exclusivo', 'audio.explicito'] },
    {
      id: 'aparencia',
      itens: [
        'aparencia.transparencia',
        'aparencia.accent',
        'aparencia.selo',
        'aparencia.tocador',
        'capas.animadas',
      ],
    },
    { id: 'idioma', itens: ['idioma.preferencia'] },
    { id: 'janela', itens: ['janela.autostart', 'janela.minimizado', 'janela.fechar'] },
    { id: 'integracoes', itens: ['scrobble.lastfm'] },
    { id: 'sobre', itens: ['sobre.versao', 'sobre.cache', 'sobre.armazenamento', 'sobre.atualizacao'] },
  ];

  export const CATALOGO_CONFIGURACAO: readonly ItemCatalogoConfiguracao[] = [
    {
      id: 'conta',
      chaveTitulo: 'conta',
      chavesDescricao: [
        'ajustes.conta.perfil',
        'ajustes.conta.conectada',
        'ajustes.conta.desconectada',
      ],
      secao: 'conta',
      palavras: {
        'pt-BR': ['perfil', 'sair', 'logout', 'tidal', 'entrar', 'conta'],
        en: ['profile', 'sign out', 'logout', 'tidal', 'sign in', 'account'],
        es: ['perfil', 'cerrar sesión', 'logout', 'tidal', 'iniciar sesión', 'cuenta'],
      },
    },
    {
      id: 'audio.qualidade',
      chaveTitulo: 'ajustes.audio.qualidade.titulo',
      chavesDescricao: ['ajustes.audio.qualidade.pendente'],
      secao: 'audio',
      palavras: {
        'pt-BR': ['lossless', 'hi-res', 'qualidade', 'aac', 'flac', 'formato', 'crossfade', 'emenda', 'transição'],
        en: ['lossless', 'hi-res', 'quality', 'aac', 'flac', 'format', 'crossfade', 'fade', 'transition'],
        es: ['lossless', 'hi-res', 'calidad', 'aac', 'flac', 'formato', 'crossfade', 'fundido', 'transición'],
      },
    },
    {
      id: 'audio.saida',
      chaveTitulo: 'ajustes.audio.saida.titulo',
      chavesDescricao: ['ajustes.audio.saida.descricao'],
      secao: 'audio',
      palavras: {
        'pt-BR': ['dispositivo', 'speaker', 'fones', 'wasapi', 'fallback', 'volume'],
        en: ['device', 'speaker', 'headphones', 'wasapi', 'fallback', 'volume'],
        es: ['dispositivo', 'altavoz', 'auriculares', 'wasapi', 'fallback', 'volumen'],
      },
    },
    {
      id: 'audio.exclusivo',
      chaveTitulo: 'ajustes.audio.exclusivo.titulo',
      chavesDescricao: ['ajustes.audio.exclusivo.descricao'],
      secao: 'audio',
      palavras: {
        'pt-BR': ['exclusivo', 'wasapi', 'bit-perfect', 'saída'],
        en: ['exclusive', 'wasapi', 'bit-perfect', 'output'],
        es: ['exclusivo', 'wasapi', 'bit-perfect', 'salida'],
      },
    },
    {
      id: 'audio.explicito',
      chaveTitulo: 'ajustes.audio.explicito.titulo',
      chavesDescricao: ['ajustes.audio.explicito.descricao'],
      secao: 'audio',
      palavras: {
        'pt-BR': ['explícito', 'explicito', 'ocultar', 'esconder', 'filtro', 'faixa'],
        en: ['explicit', 'hide', 'filter', 'track', 'content'],
        es: ['explícito', 'explicito', 'ocultar', 'filtro', 'pista'],
      },
    },
    {
      id: 'aparencia.transparencia',
      chaveTitulo: 'ajustes.aparencia.transparencia.titulo',
      chavesDescricao: ['ajustes.aparencia.transparencia.descricao'],
      secao: 'aparencia',
      palavras: {
        'pt-BR': [
          'transparência',
          'mica',
          'vidro',
          'liquid glass',
          'material',
          'fundo',
          'janela',
          'player',
        ],
        en: [
          'transparency',
          'mica',
          'glass',
          'liquid glass',
          'material',
          'background',
          'window',
          'player',
        ],
        es: [
          'transparencia',
          'mica',
          'vidrio',
          'liquid glass',
          'material',
          'fondo',
          'ventana',
          'reproductor',
        ],
      },
    },
    {
      id: 'aparencia.accent',
      chaveTitulo: 'ajustes.aparencia.accent.titulo',
      chavesDescricao: ['ajustes.aparencia.accent.descricao'],
      secao: 'aparencia',
      palavras: {
        'pt-BR': ['accent', 'cor', 'destaque', 'sistema', 'teal', 'realce', 'tema'],
        en: ['accent', 'color', 'highlight', 'system', 'teal', 'theme'],
        es: ['acento', 'color', 'destacado', 'sistema', 'teal', 'tema'],
      },
    },
    {
      id: 'aparencia.selo',
      chaveTitulo: 'ajustes.aparencia.selo.titulo',
      chavesDescricao: ['ajustes.aparencia.selo.descricao'],
      secao: 'aparencia',
      palavras: {
        'pt-BR': ['selo', 'qualidade', 'tier', 'lossless', 'hi-res', 'resolução', 'tocador', 'player'],
        en: ['badge', 'quality', 'tier', 'lossless', 'hi-res', 'resolution', 'player'],
        es: ['sello', 'calidad', 'tier', 'lossless', 'hi-res', 'resolución', 'reproductor'],
      },
    },
    {
      id: 'aparencia.tocador',
      chaveTitulo: 'ajustes.aparencia.tocador.titulo',
      chavesDescricao: ['ajustes.aparencia.tocador.descricao'],
      secao: 'aparencia',
      palavras: {
        'pt-BR': ['tocador', 'player', 'pill', 'barra', 'rodapé', 'modo', 'variante'],
        en: ['player', 'pill', 'bar', 'footer', 'mode', 'variant'],
        es: ['reproductor', 'píldora', 'barra', 'pie', 'modo', 'variante'],
      },
    },
    {
      id: 'capas.animadas',
      chaveTitulo: 'ajustes.capas.animadas.titulo',
      chavesDescricao: ['ajustes.capas.animadas.descricao'],
      secao: 'aparencia',
      palavras: {
        'pt-BR': ['capa', 'animada', 'clipe', 'vídeo'],
        en: ['artwork', 'cover', 'animated', 'clip', 'video'],
        es: ['portada', 'animada', 'clip', 'vídeo'],
      },
    },
    {
      id: 'idioma.preferencia',
      chaveTitulo: 'idioma',
      chavesDescricao: ['idioma.descricao'],
      secao: 'idioma',
      palavras: {
        'pt-BR': ['idioma', 'language', 'português', 'english', 'español', 'sistema'],
        en: ['language', 'idioma', 'portuguese', 'english', 'spanish', 'system'],
        es: ['idioma', 'language', 'portugués', 'inglés', 'español', 'sistema'],
      },
    },
    {
      id: 'janela.fechar',
      chaveTitulo: 'ajustes.janela.fechar.titulo',
      chavesDescricao: ['ajustes.janela.fechar.descricao'],
      secao: 'janela',
      palavras: {
        'pt-BR': ['fechar', 'segundo plano', 'background', 'janela', 'ocultar', 'continuar', 'tocando'],
        en: ['close', 'background', 'window', 'hide', 'keep playing', 'continue', 'playing'],
        es: ['cerrar', 'segundo plano', 'background', 'ventana', 'ocultar', 'seguir', 'sonando'],
      },
    },
    {
      id: 'janela.autostart',
      chaveTitulo: 'notif.autostart.titulo',
      chavesDescricao: ['notif.autostart.descricao'],
      secao: 'janela',
      palavras: {
        'pt-BR': ['autostart', 'iniciar', 'sistema', 'iniciar com o sistema', 'boot', 'login', 'ligar'],
        en: ['autostart', 'start', 'system', 'start with the system', 'boot', 'login'],
        es: ['autostart', 'iniciar', 'sistema', 'iniciar con el sistema', 'boot', 'login'],
      },
    },
    {
      id: 'janela.minimizado',
      chaveTitulo: 'notif.minimizado.titulo',
      chavesDescricao: ['notif.minimizado.descricao'],
      secao: 'janela',
      palavras: {
        'pt-BR': ['minimizado', 'iniciar minimizado', 'oculto', 'bandeja', 'tray', 'minimizar'],
        en: ['minimized', 'start minimized', 'hidden', 'tray', 'minimize'],
        es: ['minimizado', 'iniciar minimizado', 'oculto', 'bandeja', 'minimizar'],
      },
    },
    {
      id: 'scrobble.lastfm',
      chaveTitulo: 'ajustes.scrobble.titulo',
      chavesDescricao: ['ajustes.scrobble.descricao', 'ajustes.indisponivel'],
      secao: 'integracoes',
      palavras: {
        'pt-BR': ['last.fm', 'lastfm', 'scrobble', 'integração', 'registro', 'faixas', 'indisponível'],
        en: ['last.fm', 'lastfm', 'scrobble', 'integration', 'logging', 'tracks', 'unavailable'],
        es: ['last.fm', 'lastfm', 'scrobble', 'integración', 'registro', 'pistas', 'no disponible'],
      },
    },
    {
      id: 'sobre.versao',
      chaveTitulo: 'ajustes.sobre.versao.titulo',
      chavesDescricao: ['ajustes.sobre.versao.descricao'],
      secao: 'sobre',
      palavras: {
        'pt-BR': ['versão', 'app', 'plataforma'],
        en: ['version', 'app', 'platform', 'build'],
        es: ['versión', 'app', 'plataforma'],
      },
    },
    {
      id: 'sobre.cache',
      chaveTitulo: 'ajustes.sobre.cache.titulo',
      chavesDescricao: ['ajustes.sobre.cache.descricao'],
      secao: 'sobre',
      palavras: {
        'pt-BR': ['cache', 'tamanho', 'espaço', 'disco', 'temporário', 'dados'],
        en: ['cache', 'size', 'space', 'disk', 'temporary', 'data'],
        es: ['caché', 'cache', 'tamaño', 'espacio', 'disco', 'temporal', 'datos'],
      },
    },
    {
      id: 'sobre.armazenamento',
      chaveTitulo: 'cache.titulo',
      chavesDescricao: ['cache.descricao'],
      secao: 'sobre',
      palavras: {
        'pt-BR': ['armazenamento', 'cache', 'esvaziar', 'otimizar', 'limpar', 'espaço', 'capas', 'desfoques', 'vídeo', 'mp4'],
        en: ['storage', 'cache', 'empty', 'optimize', 'clear', 'space', 'artwork', 'video', 'mp4'],
        es: ['almacenamiento', 'caché', 'cache', 'vaciar', 'optimizar', 'limpiar', 'espacio', 'portadas', 'vídeo', 'mp4'],
      },
    },
    {
      id: 'sobre.atualizacao',
      chaveTitulo: 'ajustes.sobre.atualizacao.titulo',
      chavesDescricao: ['ajustes.sobre.atualizacao.descricao'],
      secao: 'sobre',
      palavras: {
        'pt-BR': ['atualização', 'update', 'versão', 'download', 'instalar', 'reiniciar'],
        en: ['update', 'version', 'download', 'install', 'restart'],
        es: ['actualización', 'update', 'versión', 'descargar', 'instalar', 'reiniciar'],
      },
    },
  ];

  export function itensConfiguracao(dicio: Dicionario, idioma: Idioma): ItemConfiguracao[] {
    return CATALOGO_CONFIGURACAO.map((item) => ({
      id: item.id,
      titulo: traduzir(dicio, item.chaveTitulo),
      descricao: item.chavesDescricao.map((chave) => traduzir(dicio, chave)).join(' '),
      secao: traduzir(dicio, `ajustes.secao.${item.secao}`),
      palavras: item.palavras[idioma],
    }));
  }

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
  import { authLogout, authStatus, cacheTamanho, clientInfo, contaGet, explicitAllowSet } from '../lib/ipc/commands';
  import { cacheLimpar, cachePodar } from '../lib/ipc/commands';
  import { autostart } from '../lib/janela/notificacao.svelte';
  import CrossfadeControle from '../components/player/CrossfadeControle.svelte';
  import { sessaoAuth } from '../lib/ipc/sessaoAuth.svelte';
  import { preferenciasDeCapa } from '../lib/ipc/preferenciasDeCapa.svelte';
  import type { CacheTamanho, ClientInfo, ContaInfo, PlaybackQuality } from '../lib/ipc/types';
  import { formatarBytes } from '../lib/formatarBytes';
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
  import { filtrarExplicito } from '../lib/configuracoes/explicito.svelte';
  import { contarItensVisiveis, idsVisiveis, secaoTemItemVisivel } from '../lib/configuracoes/busca';
  import { termoBuscaConfiguracoes } from '../lib/configuracoes/buscaTermo.svelte';
  import {
    definirPreferenciaIdioma,
    lerPreferenciaIdioma,
    OPCOES_IDIOMA,
  } from '../lib/configuracoes/idioma';
  import { dicionarioAtivo, idiomaAtual, t } from '../lib/i18n/index';
  import { scrobble } from '../lib/ipc/scrobble.svelte';
  import { atualizador } from '../lib/ipc/atualizador.svelte';
  import { fecharContinuaTocando } from '../lib/configuracoes/fecharContinuaTocando.svelte';
  import { saidaAudio } from '../lib/configuracoes/saida.svelte';
  import { textoFallbackSaida } from '../lib/configuracoes/saida';
  import { efeitos } from '../lib/janela/efeitos.svelte';
  import { plataforma } from '../lib/janela/plataforma.svelte';

  let { params }: { params?: { secao?: string } } = $props();

  const tocador = getTocador();

  let preferenciaIdioma = $state(lerPreferenciaIdioma());
  let logada = $state(false);
  let nome = $state<string | null>(null);
  let contaOcupada = $state(false);
  let contaErro = $state<string | null>(null);
  let contaInfo = $state<ContaInfo | null>(null);
  let info = $state<ClientInfo | null>(null);
  let infoErro = $state<string | null>(null);
  let cache = $state<CacheTamanho | null>(null);
  let cacheErro = $state<string | null>(null);
  let cacheOcupado = $state(false);
  let cacheAcaoErro = $state<string | null>(null);
  let cacheAcaoOk = $state<string | null>(null);

  const dicio = $derived(dicionarioAtivo());
  const itens = $derived(itensConfiguracao(dicio, idiomaAtual.atual));
  const buscaAtiva = $derived(termoBuscaConfiguracoes.valor.trim() !== '');
  const visiveis = $derived(idsVisiveis(itens, termoBuscaConfiguracoes.valor));
  const semResultado = $derived(visiveis.size === 0);
  const textoResultados = $derived(textoResultadosDe(visiveis.size));
  const secaoRota = $derived(params?.secao?.trim() ?? '');
  const secaoAtiva = $derived(secaoDaRota(secaoRota) ?? 'conta');
  const secoesComContagem = $derived(
    SECOES_CONFIGURACAO.map((secao) => ({
      id: secao.id,
      total: contarItensVisiveis(secao.itens, visiveis),
    })),
  );
  const opcoesQualidade = $derived(opcoesDeQualidade(info?.qualities));
  const notaVolume = $derived(
    motivoVolumeBloqueado(true, saidaAudio.volumeTravado, saidaAudio.volumeLockReason),
  );
  const textoFallback = $derived(textoFallbackSaida(saidaAudio.fallback));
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
    void autostart.carregar();
    void atualizador.carregar();
    void carregarConta();
    void carregarInfo();
    void carregarCache();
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
    if (buscaAtiva && !secaoTemItemVisivel(itensDaSecao(alvo), visiveis)) return;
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
      contaInfo = estado.signedIn ? await contaGet().catch(() => null) : null;
    } catch {
      logada = false;
      contaInfo = null;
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

  async function carregarCache(): Promise<void> {
    cacheErro = null;
    try {
      cache = await cacheTamanho();
    } catch {
      cache = null;
      cacheErro = t(dicio, 'ajustes.sobre.cache.erro');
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

  function alternarAutostart(ligado: boolean): Promise<boolean> {
    return autostart.definir(ligado);
  }

  async function esvaziarCache(): Promise<void> {
    if (cacheOcupado) return;
    cacheOcupado = true;
    cacheAcaoErro = null;
    cacheAcaoOk = null;
    try {
      const resultado = await cacheLimpar();
      cacheAcaoOk = t(dicio, 'cache.esvaziado', { total: String(resultado.removed) });
      await carregarCache();
    } catch {
      cacheAcaoErro = t(dicio, 'cache.erro');
    } finally {
      cacheOcupado = false;
    }
  }

  async function otimizarCache(): Promise<void> {
    if (cacheOcupado) return;
    cacheOcupado = true;
    cacheAcaoErro = null;
    cacheAcaoOk = null;
    try {
      const resultado = await cachePodar();
      cacheAcaoOk = t(dicio, 'cache.otimizado', {
        total: String(resultado.removed),
        bytes: formatarBytes(resultado.freedBytes, idiomaAtual.atual),
      });
      await carregarCache();
    } catch {
      cacheAcaoErro = t(dicio, 'cache.erro');
    } finally {
      cacheOcupado = false;
    }
  }

  function alternarExplicito(ligado: boolean): void {
    filtrarExplicito.definir(ligado);
    // Sincroniza o motor (regra 14): filtrar na UI = não permitir no motor.
    // Falha aqui não desfaz o filtro local.
    void explicitAllowSet(!ligado).catch(() => {});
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

  function textoResultadosDe(total: number): string {
    return t(
      dicio,
      total === 1 ? 'ajustes.busca.resultados.um' : 'ajustes.busca.resultados.outros',
      { total: String(total) },
    );
  }
</script>

<section class="pagina" aria-labelledby="settings-title">
  <header class="cabecalho">
    <h1 id="settings-title" class="titulo-pagina" data-focus-key="route-settings" tabindex="-1">{t(dicio, 'ajustes.titulo')}</h1>

    <div class="ferramentas">
      <SettingsSearch bind:valor={termoBuscaConfiguracoes.valor} />
      {#if buscaAtiva}
        <p class="resultado" role="status" aria-live="polite">{textoResultados}</p>
      {/if}
    </div>
  </header>

  <div class="layout">
    <nav class="indice" aria-label={t(dicio, 'ajustes.nav')}>
      {#each secoesComContagem as secao (secao.id)}
        {@const habilitada = secao.total > 0}
        {#if habilitada}
          <a
            class="indice-item"
            data-secao={secao.id}
            href={`#/settings/${secao.id}`}
            aria-current={secaoAtiva === secao.id ? 'location' : undefined}
          >
            <span>{t(dicio, `ajustes.secao.${secao.id}`)}</span>
            {#if buscaAtiva}
              <span class="indice-contagem" aria-hidden="true">{secao.total}</span>
              <span class="tl-visualmente-oculto">{textoResultadosDe(secao.total)}</span>
            {/if}
          </a>
        {:else}
          <span class="indice-item" data-secao={secao.id} aria-disabled="true">
            <span>{t(dicio, `ajustes.secao.${secao.id}`)}</span>
            {#if buscaAtiva}
              <span class="indice-contagem" aria-hidden="true">{secao.total}</span>
              <span class="tl-visualmente-oculto">{textoResultadosDe(secao.total)}</span>
            {/if}
          </span>
        {/if}
      {/each}
    </nav>

    <div class="conteudo">
      {#if semResultado}
        <SettingsEmpty
          titulo={t(dicio, 'ajustes.vazio.titulo')}
          termo={termoBuscaConfiguracoes.valor}
          acaoRotulo={t(dicio, 'ajustes.vazio.acao')}
          aoAcao={() => (termoBuscaConfiguracoes.valor = '')}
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
            {#if logada && contaInfo}
              <SettingRow
                id="conta.detalhes"
                titulo={t(dicio, 'ajustes.conta.detalhes')}
                descricao={[
                  contaInfo.email,
                  contaInfo.subscriptionTier
                    ? t(dicio, 'ajustes.conta.assinatura', { plano: contaInfo.subscriptionTier })
                    : t(dicio, 'ajustes.conta.sem-assinatura'),
                  t(dicio, 'ajustes.conta.pais', { pais: contaInfo.country }),
                ]
                  .filter(Boolean)
                  .join(' · ')}
              >
                <span>{contaInfo.displayName ?? nome ?? ''}</span>
              </SettingRow>
            {/if}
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
                <div class="bloco">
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
                  <CrossfadeControle desabilitado={saidaAudio.exclusivo ?? false} />
                </div>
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

            {#if visivel('audio.explicito')}
              <SettingRow
                id="audio.explicito"
                titulo={t(dicio, 'ajustes.audio.explicito.titulo')}
                descricao={t(dicio, 'ajustes.audio.explicito.descricao')}
              >
                <SettingToggle
                  rotulo={t(dicio, 'ajustes.audio.explicito.titulo')}
                  marcado={filtrarExplicito.ligado}
                  aoAlternar={alternarExplicito}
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
            {#if visivel('janela.autostart')}
              <SettingRow
                id="janela.autostart"
                titulo={t(dicio, 'notif.autostart.titulo')}
                descricao={t(dicio, 'notif.autostart.descricao')}
                erro={autostart.erro ? t(dicio, 'notif.erro') : null}
              >
                <SettingToggle
                  rotulo={t(dicio, 'notif.autostart.titulo')}
                  marcado={autostart.ligado}
                  aoAlternar={alternarAutostart}
                />
              </SettingRow>
            {/if}
            {#if visivel('janela.minimizado')}
              <SettingRow
                id="janela.minimizado"
                titulo={t(dicio, 'notif.minimizado.titulo')}
                descricao={t(dicio, 'notif.minimizado.descricao')}
                erro={fecharContinuaTocando.erro ? t(dicio, 'ajustes.janela.fechar.erro') : null}
              >
                <SettingToggle
                  rotulo={t(dicio, 'notif.minimizado.titulo')}
                  marcado={fecharContinuaTocando.ligado}
                  aoAlternar={alternarFecharContinua}
                />
              </SettingRow>
            {/if}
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

        {#if secaoTemItemVisivel(itensDaSecao('integracoes'), visiveis)}
          <SettingsSection id="integracoes" titulo={t(dicio, 'ajustes.secao.integracoes')} descricao={t(dicio, 'ajustes.scrobble.secao')}>
            {#if visivel('scrobble.lastfm')}
              <SettingRow
                id="scrobble.lastfm"
                titulo={t(dicio, 'ajustes.scrobble.titulo')}
                descricao={descricaoScrobble}
                disponivel={scrobble.disponivel}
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
            {#if visivel('sobre.versao')}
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
            {/if}
            {#if visivel('sobre.cache')}
              <SettingRow
                id="sobre.cache"
                titulo={t(dicio, 'ajustes.sobre.cache.titulo')}
                descricao={t(dicio, 'ajustes.sobre.cache.descricao')}
                disponivel={cache === null && cacheErro === null ? null : true}
                erro={cacheErro}
              >
                {#if cache}
                  <span class="valor-versao"
                    >{formatarBytes(cache.bytes, idiomaAtual.atual)} · {t(
                      dicio,
                      'ajustes.sobre.cache.arquivos',
                      {
                        total: String(cache.arquivos),
                      },
                    )}</span
                  >
                {/if}
              </SettingRow>
            {/if}
            {#if visivel('sobre.armazenamento')}
              <SettingRow
                id="sobre.armazenamento"
                titulo={t(dicio, 'cache.titulo')}
                descricao={t(dicio, 'cache.descricao')}
                erro={cacheAcaoErro}
                controleLargo
              >
                <div class="bloco">
                  {#if cache}
                    <span class="valor-versao"
                      >{formatarBytes(cache.bytes, idiomaAtual.atual)} · {t(
                        dicio,
                        'ajustes.sobre.cache.arquivos',
                        {
                          total: String(cache.arquivos),
                        },
                      )}</span
                    >
                  {/if}
                  <div class="acoes-linha">
                    <Botao variante="secundario" desabilitado={cacheOcupado} aoClicar={esvaziarCache}>
                      {t(dicio, 'cache.esvaziar')}
                    </Botao>
                    <Botao variante="secundario" desabilitado={cacheOcupado} aoClicar={otimizarCache}>
                      {t(dicio, 'cache.otimizar')}
                    </Botao>
                  </div>
                  {#if cacheOcupado}
                    <p class="nota" role="status">{t(dicio, 'cache.ocupado')}</p>
                  {/if}
                  {#if cacheAcaoOk !== null}
                    <p class="nota" role="status">{cacheAcaoOk}</p>
                  {/if}
                </div>
              </SettingRow>
            {/if}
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

  .cabecalho {
    display: block flex;
    flex-wrap: wrap;
    align-items: end;
    justify-content: space-between;
    gap: var(--tl-space-lg);
  }

  .titulo-pagina {
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-title-size);
    font-weight: var(--tl-type-title-weight);
    line-height: var(--tl-type-title-line-height);
    letter-spacing: var(--tl-type-title-tracking);
    text-wrap: balance;

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
      border-radius: var(--tl-radius-sm);
    }
  }

  .ferramentas {
    display: block grid;
    flex: 0 1 var(--tl-size-context-menu);
    gap: var(--tl-space-xs);
    min-inline-size: 0;
  }

  .resultado {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-caption-size);
    font-variant-numeric: tabular-nums;
    line-height: var(--tl-type-caption-line-height);
  }

  .layout {
    display: block flex;
    flex-wrap: wrap;
    align-items: start;
    gap: var(--tl-space-xl);
  }

  .indice {
    display: block grid;
    flex: 0 0 var(--tl-size-visualizer);
    gap: var(--tl-space-xxs);
    position: sticky;
    inset-block-start: calc(var(--tl-size-top-bar) + var(--tl-space-lg));
  }

  .indice-item {
    display: block flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--tl-space-xs);
    padding-block: var(--tl-space-xs);
    padding-inline: var(--tl-space-sm);
    border-radius: var(--tl-radius-md);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    text-decoration: none;

    &:hover:not([aria-disabled='true']) {
      background-color: var(--tl-color-overlay-hover);
      color: var(--tl-color-text-primary);
    }

    &[aria-current='location'] {
      background-color: var(--tl-color-overlay-selected);
      color: var(--tl-color-text-primary);
      font-weight: var(--tl-type-weight-medium);
    }

    &[aria-disabled='true'] {
      color: var(--tl-color-text-muted);
      cursor: default;
    }

    &:focus-visible {
      outline: var(--tl-size-focus-ring) solid var(--tl-color-focus);
      outline-offset: var(--tl-size-focus-offset);
    }
  }

  .indice-contagem {
    color: inherit;
    font-size: var(--tl-type-caption-size);
    font-variant-numeric: tabular-nums;
  }

  .conteudo {
    display: block grid;
    flex: 1 1 auto;
    gap: var(--tl-space-xxl);
    min-inline-size: 0;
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

  .acoes-linha {
    display: block flex;
    flex-wrap: wrap;
    gap: var(--tl-space-sm);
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
