import { createContext } from 'svelte';
import { urlDaCapa } from '../ipc/capas';
import type {
  PlaybackQuality,
  QueueScope,
  QueueSource,
  QueueStatus,
  QueueView,
  TrackRef,
} from '../ipc/types';
import {
  acomodarSeek,
  alvoSeekMs,
  criarArmazemSeek,
  INTERVALO_ENVIO_SEEK_MS,
  limparSeek,
  pedirSeek,
  seekDevido,
  selecionarExibicaoMs,
  selecionarFracao,
  temSeekNaoEnviado,
  type ArmazemSeek,
} from './maquinaSeek';
import { deveEnviarVolumeAgora, INTERVALO_ENVIO_VOLUME_MS, limitarVolume01 } from './maquinaVolume';
import type { Dicionario } from '../i18n/dicionario';
import type { FaixaNotificada } from '../janela/notificacao.svelte';
import { t } from '../i18n/dicionario';
import { ptBR } from '../i18n/pt-BR';
import { interpolarPonteiro } from './ponteiro';
import { preferenciaVolume, PreferenciaVolume } from './preferenciaVolume.svelte';
import { proximoModoRepeticao } from './repeticao';

export interface FotoFaixa {
  idFaixa: string;
  titulo: string | null;
  artista: string | null;
  album: string | null;
  artistaId?: string | null;
  albumId?: string | null;
  artistas?: { id: string; name: string }[];
  capa: string | null;
  capaGrande?: string | null;
  qualidades?: string[];
}

const TAMANHO_CAPA_TOCADOR = 160;
const TAMANHO_CAPA_TELA = 640;

export interface DependenciasTocador {
  agoraMs: () => number;
  agendar: (atrasoMs: number, acao: () => void) => () => void;
  status: () => Promise<QueueStatus>;
  faixa: (trackId: string) => Promise<TrackRef>;
  qualidade: (quality: PlaybackQuality) => Promise<QueueStatus>;
  fila: () => Promise<QueueView>;
  play: (trackId?: string) => Promise<QueueStatus>;
  pause: () => Promise<QueueStatus>;
  next: () => Promise<QueueStatus>;
  previous: () => Promise<QueueStatus>;
  seek: (seconds: number) => Promise<QueueStatus>;
  volume: (nivel: number, force: boolean) => Promise<QueueStatus>;
  mute: (muted: boolean) => Promise<QueueStatus>;
  shuffle: () => Promise<QueueStatus>;
  playShuffled: (trackIds: string[], origem?: QueueSource | null) => Promise<QueueStatus>;
  playScope: (scope: QueueScope) => Promise<QueueStatus>;
  unshuffle: () => Promise<QueueStatus>;
  repeat: (mode: string) => Promise<QueueStatus>;
  definirFila: (
    trackIds: string[],
    index: number,
    origem?: QueueSource | null,
  ) => Promise<QueueStatus>;
  tocarLista: (
    trackIds: string[],
    index: number,
    origem?: QueueSource | null,
  ) => Promise<QueueStatus>;
  assinar: (handler: (status: QueueStatus) => void) => Promise<() => void>;
  preferencia?: PreferenciaVolume;
  dicio?: Dicionario | null;
  notificar?: (faixa: FaixaNotificada) => void;
}

export const [getTocador, setTocador] = createContext<Tocador>();

export class Tocador {
  foto = $state<FotoFaixa | null>(null);
  faixaId = $state('');
  tocando = $state(false);
  posicaoMs = $state(0);
  duracaoMs = $state(0);
  volume = $state(1);
  volumeTravado = $state(false);
  volumeLockReason = $state<string | null>(null);
  volumeConhecido = $state(false);
  qualidadePedida = $state<string | null>(null);
  embaralhado = $state(false);
  repeat = $state<string | null>(null);
  modosRepeticao = $state<string[]>(['Off', 'All', 'One']);
  erro = $state<string | null>(null);
  erroVolume = $state<string | null>(null);
  erroQualidade = $state<string | null>(null);
  origem = $state<QueueSource | null>(null);
  qualidadeRotulo = $state<string | null>(null);
  qualidadeTier = $state<string | null>(null);
  buffering = $state(false);
  relogioMs = $state(0);
  mudo = $state(false);
  salvaFaixa = $state<boolean | null>(null);

  readonly armazemSeek: ArmazemSeek = criarArmazemSeek();

  exibicaoMs = $derived.by(() => this.exibicao(this.relogioMs));

  fracao = $derived(selecionarFracao(this.exibicaoMs, this.duracaoMs));

  #relatoEm = 0;
  #volumeUltimoEnvio: number | null = null;
  #volumePendente: number | null = null;
  #cancelarVolume: (() => void) | null = null;
  #cancelarSeek: (() => void) | null = null;
  #ocupadoReproducao = false;
  #preferenciaAplicada = false;

  readonly preferencia: PreferenciaVolume;

  constructor(private readonly deps: DependenciasTocador) {
    this.relogioMs = deps.agoraMs();
    this.#relatoEm = this.relogioMs;
    this.preferencia = deps.preferencia ?? preferenciaVolume;
  }

  baterRelogio(): void {
    this.relogioMs = this.deps.agoraMs();
  }

  async atualizar(): Promise<void> {
    try {
      this.aplicar(await this.deps.status());
    } catch (erro) {
      this.erro = mensagem(erro, this.deps.dicio);
      return;
    }
    try {
      const fila = await this.deps.fila();
      this.embaralhado = fila.shuffled === true;
      if (this.origem === null) this.origem = fila.source;
    } catch (erro) {
      this.erro = mensagem(erro, this.deps.dicio);
    }
  }

  async alternarReproducao(): Promise<void> {
    if (this.#ocupadoReproducao) return;
    this.#ocupadoReproducao = true;
    try {
      this.aplicar(this.tocando ? await this.deps.pause() : await this.deps.play());
    } catch (erro) {
      this.erro = mensagem(erro, this.deps.dicio);
    } finally {
      this.#ocupadoReproducao = false;
    }
  }

  async anterior(): Promise<void> {
    if (this.faixaId === '') return;
    try {
      this.aplicar(await this.deps.previous());
    } catch (erro) {
      this.erro = mensagem(erro, this.deps.dicio);
    }
  }

  async proxima(): Promise<void> {
    if (this.faixaId === '') return;
    try {
      this.aplicar(await this.deps.next());
    } catch (erro) {
      this.erro = mensagem(erro, this.deps.dicio);
    }
  }

  pedirSeekVisual(fracao: number): void {
    const agora = this.deps.agoraMs();
    this.relogioMs = agora;
    const acao = pedirSeek(this.armazemSeek, fracao, this.posicaoMs, this.duracaoMs, agora);
    if (acao.tipo === 'enviar') void this.enviarSeek(acao.segundos);
    if (acao.tipo === 'adiar') this.agendarSeek();
  }

  confirmarSeek(fracao: number): void {
    this.pedirSeekVisual(fracao);
    const devido = seekDevido(this.armazemSeek, this.deps.agoraMs());
    if (devido !== null) void this.enviarSeek(devido);
  }

  cancelarSeek(): void {
    limparSeek(this.armazemSeek);
    this.#cancelarSeek?.();
    this.#cancelarSeek = null;
    this.relogioMs = this.deps.agoraMs();
  }

  async definirVolume(nivel: number): Promise<void> {
    if (this.volumeTravado || !this.volumeConhecido) return;
    const limitado = limitarVolume01(nivel);
    this.volume = limitado;
    this.erroVolume = null;
    const agora = this.deps.agoraMs();
    if (deveEnviarVolumeAgora(this.#volumeUltimoEnvio, agora)) {
      this.#volumeUltimoEnvio = agora;
      this.#volumePendente = null;
      this.#cancelarVolume?.();
      this.#cancelarVolume = null;
      await this.enviarVolume(limitado);
      return;
    }
    this.#volumePendente = limitado;
    this.agendarVolume();
  }

  confirmarVolume(): void {
    if (this.#volumePendente === null) return;
    const pendente = this.#volumePendente;
    this.#volumePendente = null;
    this.#cancelarVolume?.();
    this.#cancelarVolume = null;
    this.#volumeUltimoEnvio = this.deps.agoraMs();
    void this.enviarVolume(pendente);
  }

  async alternarMudo(): Promise<void> {
    await this.enviarMudo(!this.mudo);
  }

  async definirQualidade(qualidade: PlaybackQuality): Promise<boolean> {
    this.erroQualidade = null;
    try {
      this.aplicar(await this.deps.qualidade(qualidade));
      return true;
    } catch (erro) {
      this.erroQualidade = mensagem(erro, this.deps.dicio);
      return false;
    }
  }

  async tocarLista(
    trackIds: readonly string[],
    indice: number,
    origem: QueueSource | null = null,
  ): Promise<boolean> {
    const faixas = faixasValidas(trackIds);
    if (faixas.length === 0) return false;
    try {
      this.aplicar(await this.deps.tocarLista(faixas, Math.max(0, indice), origem));
      await this.lerFila();
      return true;
    } catch (erro) {
      this.erro = mensagem(erro, this.deps.dicio);
      return false;
    }
  }

  async tocarEmbaralhado(
    trackIds: readonly string[],
    origem: QueueSource | null = null,
  ): Promise<boolean> {
    const faixas = faixasValidas(trackIds);
    if (faixas.length === 0) return false;
    try {
      this.aplicar(await this.deps.playShuffled(faixas, origem));
      await this.lerFila();
      return true;
    } catch (erro) {
      this.erro = mensagem(erro, this.deps.dicio);
      return false;
    }
  }

  async tocarEscopo(kind: string): Promise<boolean> {
    const semente = Math.floor(Math.random() * 0x1_0000_0000);
    try {
      this.aplicar(await this.deps.playScope({ kind, seed: semente }));
      await this.lerFila();
      return true;
    } catch (erro) {
      this.erro = mensagem(erro, this.deps.dicio);
      return false;
    }
  }

  async tocarArtistaEmbaralhado(artistaId: string): Promise<boolean> {
    const id = artistaId.trim();
    if (id === '') return false;
    const numerico = Number(id);
    const escopo: QueueScope = Number.isInteger(numerico)
      ? { kind: 'artists', container: numerico }
      : { kind: 'artists' };
    try {
      this.aplicar(await this.deps.playScope(escopo));
      await this.lerFila();
      return true;
    } catch (erro) {
      this.erro = mensagem(erro, this.deps.dicio);
      return false;
    }
  }

  async alternarEmbaralhamento(): Promise<void> {
    if (this.faixaId === '') return;
    try {
      this.aplicar(this.embaralhado ? await this.deps.unshuffle() : await this.deps.shuffle());
      await this.lerFila();
    } catch (erro) {
      this.erro = mensagem(erro, this.deps.dicio);
    }
  }

  async alternarRepeticao(): Promise<void> {
    if (this.faixaId === '') return;
    try {
      this.aplicar(await this.deps.repeat(proximoModoRepeticao(this.repeat, this.modosRepeticao)));
    } catch (erro) {
      this.erro = mensagem(erro, this.deps.dicio);
    }
  }

  assinarEventos(): () => void {
    let parado = false;
    let parar: (() => void) | null = null;
    void this.deps.assinar((status) => this.aplicar(status)).then((limpar) => {
      if (parado) limpar();
      else parar = limpar;
    });
    return () => {
      parado = true;
      parar?.();
      this.#cancelarSeek?.();
      this.#cancelarVolume?.();
      this.#cancelarSeek = null;
      this.#cancelarVolume = null;
    };
  }

  private async lerFila(): Promise<void> {
    const fila = await this.deps.fila();
    this.embaralhado = fila.shuffled === true;
  }

  private exibicao(agoraMs: number): number {
    if (alvoSeekMs(this.armazemSeek, agoraMs) !== null) {
      return selecionarExibicaoMs(this.armazemSeek, this.posicaoMs, this.duracaoMs, agoraMs);
    }
    return interpolarPonteiro(
      {
        posicaoMs: this.posicaoMs,
        duracaoMs: this.duracaoMs,
        emMs: this.#relatoEm,
        tocando: this.tocando,
      },
      agoraMs,
    );
  }

  private aplicar(status: QueueStatus): void {
    const trackId = typeof status.trackId === 'string' ? status.trackId : this.faixaId;
    const faixaNova = trackId !== this.faixaId;
    const posicaoMs = numeroOuNulo(status.positionMs);
    const duracaoMs = numeroOuNulo(status.durationMs);
    const volume = numeroOuNulo(status.volume);

    if (faixaNova || trackId === '') limparSeek(this.armazemSeek);
    else if (posicaoMs !== null) acomodarSeek(this.armazemSeek, posicaoMs);
    this.faixaId = trackId;
    if (faixaNova) this.trocarFoto(trackId);
    if (posicaoMs !== null) this.posicaoMs = Math.max(0, posicaoMs);
    else if (faixaNova) this.posicaoMs = 0;
    if (duracaoMs !== null) this.duracaoMs = Math.max(0, duracaoMs);
    else if (faixaNova) this.duracaoMs = 0;
    if (typeof status.isPlaying === 'boolean') this.tocando = status.isPlaying;
    this.#relatoEm = this.deps.agoraMs();
    this.relogioMs = this.#relatoEm;
    if (status.error !== undefined) this.erro = status.error;
    else if (faixaNova) this.erro = null;
    if (typeof status.buffering === 'boolean') this.buffering = status.buffering;
    else if (faixaNova) this.buffering = false;
    if (status.repeat !== undefined) this.repeat = status.repeat;
    if (status.source !== undefined) this.origem = status.source;
    if (faixaNova) this.salvaFaixa = status.saved ?? null;
    else if (status.saved !== undefined && status.saved !== null) {
      this.salvaFaixa = status.saved;
    }
    if (faixaNova) {
      this.qualidadeRotulo = status.qualityLabel ?? null;
      this.qualidadeTier = status.qualityTier ?? null;
    } else {
      if (status.qualityLabel !== undefined && status.qualityLabel !== null) {
        this.qualidadeRotulo = status.qualityLabel;
      }
      if (status.qualityTier !== undefined && status.qualityTier !== null) {
        this.qualidadeTier = status.qualityTier;
      }
    }
    if (status.muted !== undefined && status.muted !== null) {
      this.mudo = status.muted;
    } else if (volume !== null) {
      this.mudo = volume === 0;
    }
    if (status.qualityRequested !== undefined && status.qualityRequested !== null) {
      this.qualidadePedida = status.qualityRequested;
    }
    if (this.#volumePendente === null) {
      if (volume !== null) {
        this.volume = volume;
        this.volumeConhecido = true;
      }
      if (status.volumeLocked !== undefined && status.volumeLocked !== null) {
        this.volumeTravado = status.volumeLocked;
        this.volumeLockReason = status.volumeLockReason ?? null;
      } else if (status.volumeForced !== undefined && status.volumeForced !== null) {
        this.volumeTravado = status.volumeForced;
        this.volumeLockReason = null;
      }
    }
    this.restaurarPreferencia();
  }

  private restaurarPreferencia(): void {
    if (this.#preferenciaAplicada || !this.volumeConhecido) return;
    this.#preferenciaAplicada = true;
    void this.aplicarPreferencia(this.preferencia.nivel, this.preferencia.mudo);
  }

  private async aplicarPreferencia(nivel: number | null, mudo: boolean | null): Promise<void> {
    if (nivel !== null && !this.volumeTravado && Math.abs(nivel - this.volume) > 0.0005) {
      await this.enviarVolume(nivel, false);
    }
    if (mudo !== null && mudo !== this.mudo) await this.enviarMudo(mudo, false);
  }

  private trocarFoto(trackId: string): void {
    this.foto = null;
    if (trackId === '') return;
    this.deps.faixa(trackId).then(
      (ref) => {
        if (this.faixaId !== trackId) return;
        this.foto = {
          idFaixa: trackId,
          titulo: ref.title,
          artista: ref.artist,
          album: ref.album,
          artistaId: ref.artistId ?? null,
          albumId: ref.albumId ?? null,
          artistas: ref.artists ?? [],
          capa: urlDaCapa(ref.images, ref.imageId, TAMANHO_CAPA_TOCADOR),
          capaGrande: urlDaCapa(ref.images, ref.imageId, TAMANHO_CAPA_TELA),
          qualidades: ref.qualities ?? [],
        };
        try {
          this.deps.notificar?.({
            titulo: ref.title ?? trackId,
            artista: ref.artist ?? null,
            capa: urlDaCapa(ref.images, ref.imageId, TAMANHO_CAPA_TOCADOR),
          });
        } catch {
          // Notificação é melhor-esforço e nunca quebra a reprodução.
        }
      },
      () => undefined,
    );
  }

  private agendarSeek(): void {
    this.#cancelarSeek?.();
    this.#cancelarSeek = this.deps.agendar(INTERVALO_ENVIO_SEEK_MS, () => {
      const devido = seekDevido(this.armazemSeek, this.deps.agoraMs());
      if (devido !== null) {
        void this.enviarSeek(devido);
        return;
      }
      if (temSeekNaoEnviado(this.armazemSeek)) this.agendarSeek();
    });
  }

  private agendarVolume(): void {
    this.#cancelarVolume?.();
    this.#cancelarVolume = this.deps.agendar(INTERVALO_ENVIO_VOLUME_MS, () => {
      const pendente = this.#volumePendente;
      if (pendente === null) return;
      const agora = this.deps.agoraMs();
      if (!deveEnviarVolumeAgora(this.#volumeUltimoEnvio, agora)) {
        this.agendarVolume();
        return;
      }
      this.#volumeUltimoEnvio = agora;
      this.#volumePendente = null;
      void this.enviarVolume(pendente);
    });
  }

  private async enviarSeek(segundos: number): Promise<void> {
    try {
      this.aplicar(await this.deps.seek(segundos));
    } catch (erro) {
      this.erro = mensagem(erro, this.deps.dicio);
    }
  }

  private async enviarVolume(nivel: number, salvar = true): Promise<void> {
    try {
      this.#volumePendente = null;
      this.aplicar(await this.deps.volume(nivel, false));
      if (salvar) this.preferencia.definir(this.volume, this.mudo);
    } catch (erro) {
      this.erroVolume = mensagem(erro, this.deps.dicio);
    }
  }

  private async enviarMudo(mudo: boolean, salvar = true): Promise<void> {
    try {
      this.aplicar(await this.deps.mute(mudo));
      if (salvar) this.preferencia.definir(this.volume, this.mudo);
    } catch (erro) {
      this.erroVolume = mensagem(erro, this.deps.dicio);
    }
  }
}

function faixasValidas(trackIds: readonly string[]): string[] {
  return trackIds.filter((id) => id !== '');
}

function numeroOuNulo(valor: unknown): number | null {
  return typeof valor === 'number' && Number.isFinite(valor) ? valor : null;
}

function mensagem(erro: unknown, dicio?: Dicionario | null): string {
  if (erro !== null && typeof erro === 'object' && 'message' in erro) {
    const texto = erro.message;
    if (typeof texto === 'string' && texto.length > 0) return texto;
  }
  return t(dicio ?? ptBR, 'player.erro-engine');
}
