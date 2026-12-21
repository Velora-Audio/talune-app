import {
  deviceSelect,
  devicesList,
  exclusiveSet,
  onQueueStatus,
  queueStatus,
} from '../ipc/commands';
import type { DeviceSummary, OutputFallback, QueueStatus } from '../ipc/types';
import { descreverErroDeSaida } from './saida';

class SaidaAudio {
  dispositivos = $state<DeviceSummary[] | null>(null);
  selecionado = $state<string | null>(null);
  seguirPadrao = $state<boolean>(true);
  modo = $state<string | null>(null);
  exclusivo = $state<boolean | null>(null);
  volumeTravado = $state(false);
  volumeLockReason = $state<string | null>(null);
  fallback = $state<OutputFallback | null>(null);
  carregando = $state(false);
  erro = $state<string | null>(null);

  async carregarDispositivos(): Promise<void> {
    this.carregando = true;
    this.erro = null;
    try {
      const lista = await devicesList();
      this.dispositivos = lista;
    } catch (erro) {
      this.erro = descreverErroDeSaida(erro);
    } finally {
      this.carregando = false;
    }
  }

  async lerEstado(): Promise<void> {
    try {
      this.aplicar(await queueStatus());
    } catch (erro) {
      this.erro = descreverErroDeSaida(erro);
    }
  }

  async selecionar(id: string | null): Promise<void> {
    this.erro = null;
    try {
      const status = await deviceSelect(id);
      this.seguirPadrao = id === null;
      this.aplicar(status);
    } catch (erro) {
      this.erro = descreverErroDeSaida(erro);
    }
  }

  async definirExclusivo(ligado: boolean): Promise<boolean> {
    this.erro = null;
    try {
      const status = await exclusiveSet(ligado);
      this.aplicar(status);
      return status.mode === 'exclusive';
    } catch (erro) {
      this.erro = descreverErroDeSaida(erro);
      return false;
    }
  }

  aplicar(status: QueueStatus): void {
    this.modo = status.mode;
    this.exclusivo = status.mode === 'exclusive' ? true : status.mode === 'shared' ? false : null;
    if (this.seguirPadrao) this.selecionado = null;
    else if (status.deviceId !== null) this.selecionado = status.deviceId;
    this.volumeTravado = status.volumeLocked === true;
    this.volumeLockReason = status.volumeLockReason;
    this.fallback = status.fallback;
  }

  assinar(): () => void {
    let parado = false;
    let parar: (() => void) | null = null;
    void onQueueStatus((status) => this.aplicar(status)).then((limpar) => {
      if (parado) limpar();
      else parar = limpar;
    });
    return () => {
      parado = true;
      parar?.();
    };
  }
}

export const saidaAudio = new SaidaAudio();
