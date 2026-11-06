import { createContext } from 'svelte';
import type { LibraryResults, QueueStatus, QueueView } from '../ipc/types';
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
import { embaralharOrdem } from './embaralhar';
import { interpolarPonteiro } from './ponteiro';
import { proximoModoRepeticao } from './repeticao';

export interface FotoFaixa {
  idFaixa: string;
  titulo: string;
  artista: string;
  album: string | null;
}

export interface DependenciasTocador {
  agoraMs: () => number;
  agendar: (atrasoMs: number, acao: () => void) => () => void;
  status: () => Promise<QueueStatus>;
  fila: () => Promise<QueueView>;
  play: (trackId?: string) => Promise<QueueStatus>;
  pause: () => Promise<QueueStatus>;
  next: () => Promise<QueueStatus>;
  previous: () => Promise<QueueStatus>;
  seek: (seconds: number) => Promise<QueueStatus>;
  volume: (nivel: number, force: boolean) => Promise<QueueStatus>;
  shuffle: () => Promise<QueueStatus>;
  unshuffle: () => Promise<QueueStatus>;
  repeat: (mode: string) => Promise<QueueStatus>;
  biblioteca: () => Promise<LibraryResults>;
  definirFila: (trackIds: string[], index: number) => Promise<QueueStatus>;
  assinar: (handler: (status: QueueStatus) => void) => Promise<() => void>;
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
  volumeConhecido = $state(false);
  embaralhado = $state(false);
  repeat = $state<string | null>(null);
  erro = $state<string | null>(null);
  erroVolume = $state<string | null>(null);
  origem = $state<string | null>(null);
  qualidadeRotulo = $state<string | null>(null);
  qualidadeTier = $state<string | null>(null);
  ocupadoBiblioteca = $state(false);
  buffering = $state(false);
  relogioMs = $state(0);

  readonly armazemSeek: ArmazemSeek = criarArmazemSeek();

  exibicaoMs = $derived.by(() => this.exibicao(this.relogioMs));

  fracao = $derived(selecionarFracao(this.exibicaoMs, this.duracaoMs));

  #relatoEm = 0;
  #volumeUltimoEnvio: number | null = null;
  #volumePendente: number | null = null;
  #cancelarVolume: (() => void) | null = null;
  #cancelarSeek: (() => void) | null = null;

  constructor(private readonly deps: DependenciasTocador) {
    this.relogioMs = deps.agoraMs();
    this.#relatoEm = this.relogioMs;
  }

  baterRelogio(): void {
    this.relogioMs = this.deps.agoraMs();
  }

  async atualizar(): Promise<void> {
    try {
      this.aplicar(await this.deps.status());
    } catch (erro) {
      this.erro = mensagem(erro);
      return;
    }
    try {
      const fila = await this.deps.fila();
      this.embaralhado = fila.shuffled === true;
      if (this.origem === null) this.origem = fila.sourceTitle;
    } catch (erro) {
      this.erro = mensagem(erro);
    }
  }

  async alternarReproducao(): Promise<void> {
    if (this.faixaId === '') return;
    try {
      this.aplicar(this.tocando ? await this.deps.pause() : await this.deps.play());
    } catch (erro) {
      this.erro = mensagem(erro);
    }
  }

  async anterior(): Promise<void> {
    if (this.faixaId === '') return;
    try {
      this.aplicar(await this.deps.previous());
    } catch (erro) {
      this.erro = mensagem(erro);
    }
  }

  async proxima(): Promise<void> {
    if (this.faixaId === '') return;
    try {
      this.aplicar(await this.deps.next());
    } catch (erro) {
      this.erro = mensagem(erro);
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

  async tocarBibliotecaEmbaralhada(): Promise<void> {
    if (this.ocupadoBiblioteca) return;
    this.ocupadoBiblioteca = true;
    this.erro = null;
    try {
      const biblioteca = await this.deps.biblioteca();
      const faixas = biblioteca.tracks.map((faixa) => faixa.trackId).filter((id) => id !== '');
      if (faixas.length === 0) {
        this.erro = 'A biblioteca está vazia.';
        return;
      }
      this.aplicar(await this.deps.definirFila(embaralharOrdem(faixas), 0));
      this.aplicar(await this.deps.play());
    } catch (erro) {
      this.erro = mensagem(erro);
    } finally {
      this.ocupadoBiblioteca = false;
    }
  }

  async alternarEmbaralhamento(): Promise<void> {
    if (this.faixaId === '') return;
    try {
      if (this.embaralhado) await this.deps.unshuffle();
      else await this.deps.shuffle();
      const fila = await this.deps.fila();
      this.embaralhado = fila.shuffled === true;
    } catch (erro) {
      this.erro = mensagem(erro);
    }
  }

  async alternarRepeticao(): Promise<void> {
    if (this.faixaId === '') return;
    try {
      this.aplicar(await this.deps.repeat(proximoModoRepeticao(this.repeat)));
    } catch (erro) {
      this.erro = mensagem(erro);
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
    const faixaNova = status.trackId !== this.faixaId;
    if (faixaNova || status.trackId === '') limparSeek(this.armazemSeek);
    else acomodarSeek(this.armazemSeek, status.positionMs);
    this.faixaId = status.trackId;
    this.foto = null;
    this.posicaoMs = status.positionMs;
    this.duracaoMs = status.durationMs;
    this.tocando = status.isPlaying;
    this.#relatoEm = this.deps.agoraMs();
    this.relogioMs = this.#relatoEm;
    this.erro = status.error;
    this.buffering = status.buffering === true;
    this.repeat = status.repeat;
    this.origem = status.sourceTitle;
    this.qualidadeRotulo = status.qualityLabel;
    this.qualidadeTier = status.qualityTier;
    if (this.#volumePendente === null) {
      if (status.volume !== null) {
        this.volume = status.volume;
        this.volumeConhecido = true;
      }
      this.volumeTravado = status.volumeForced === true;
    }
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
      this.erro = mensagem(erro);
    }
  }

  private async enviarVolume(nivel: number): Promise<void> {
    try {
      this.#volumePendente = null;
      this.aplicar(await this.deps.volume(nivel, false));
    } catch (erro) {
      this.erroVolume = mensagem(erro);
    }
  }
}

function mensagem(erro: unknown): string {
  if (erro !== null && typeof erro === 'object' && 'message' in erro) {
    const texto = erro.message;
    if (typeof texto === 'string' && texto.length > 0) return texto;
  }
  return 'erro no engine';
}
