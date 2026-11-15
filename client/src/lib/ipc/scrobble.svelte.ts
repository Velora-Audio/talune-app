import {
  scrobbleComplete,
  scrobbleEnabledGet,
  scrobbleEnabledSet,
  scrobbleLogin,
  scrobbleLogout,
  scrobbleStatus,
} from './commands';

const INTERVALO_CONFIRMACAO_MS = 5000;

let leitura: Promise<void> | null = null;
let temporizador: ReturnType<typeof setInterval> | null = null;
let prazo = 0;

function codigoDoErro(erro: unknown): string | null {
  if (typeof erro === 'object' && erro !== null) {
    const codigo = (erro as { code?: unknown }).code;
    if (typeof codigo === 'string') return codigo;
  }
  return null;
}

function recusaPorContrato(erro: unknown): boolean {
  const codigo = codigoDoErro(erro);
  return codigo === 'unsupported_method' || codigo === 'unsupported_capability';
}

function esperaAutorizacao(erro: unknown): boolean {
  if (typeof erro !== 'object' || erro === null) return false;
  const corpo = erro as { code?: unknown; retryable?: unknown };
  return corpo.code === 'unauthorized' && corpo.retryable === true;
}

class Scrobble {
  conectado = $state(false);
  usuario = $state<string | null>(null);
  pendentes = $state<number | null>(null);
  habilitado = $state(false);
  disponivel = $state(true);
  loginId = $state<string | null>(null);
  aguardando = $state(false);
  ocupado = $state(false);
  erro = $state<string | null>(null);

  carregar(): Promise<void> {
    leitura ??= this.ler();
    return leitura;
  }

  async atualizarStatus(): Promise<void> {
    try {
      const estado = await scrobbleStatus();
      this.aplicarEstado(estado.connected, estado.username ?? null, estado.pending ?? null);
      this.disponivel = true;
    } catch (erro) {
      if (recusaPorContrato(erro)) this.disponivel = false;
    }
  }

  private async ler(): Promise<void> {
    try {
      const [estado, opcao] = await Promise.all([scrobbleStatus(), scrobbleEnabledGet()]);
      this.aplicarEstado(estado.connected, estado.username ?? null, estado.pending ?? null);
      this.habilitado = opcao.enabled;
      this.disponivel = true;
    } catch (erro) {
      leitura = null;
      if (recusaPorContrato(erro)) this.disponivel = false;
      throw erro;
    }
  }

  private aplicarEstado(conectado: boolean, usuario: string | null, pendentes: number | null): void {
    this.conectado = conectado;
    this.usuario = conectado ? usuario : null;
    this.pendentes = pendentes;
    if (conectado) {
      this.limparTemporizador();
      this.aguardando = false;
      this.loginId = null;
    } else {
      this.pararConfirmacao();
    }
  }

  async definirHabilitado(ligado: boolean): Promise<boolean> {
    this.erro = null;
    try {
      const opcao = await scrobbleEnabledSet(ligado);
      this.habilitado = opcao.enabled;
      return true;
    } catch {
      this.erro = 'Não foi possível salvar a preferência de scrobble.';
      return false;
    }
  }

  async conectar(): Promise<boolean> {
    if (this.ocupado) return false;
    this.ocupado = true;
    this.erro = null;
    try {
      const desafio = await scrobbleLogin();
      this.loginId = desafio.loginId;
      this.aguardando = true;
      prazo = Date.now() + desafio.expiresIn * 1000;
      this.iniciarConfirmacao();
      return true;
    } catch (erro) {
      if (recusaPorContrato(erro)) this.disponivel = false;
      else this.erro = 'Não foi possível abrir a autorização do Last.fm.';
      return false;
    } finally {
      this.ocupado = false;
    }
  }

  private iniciarConfirmacao(): void {
    this.limparTemporizador();
    temporizador = setInterval(() => {
      void this.concluir();
    }, INTERVALO_CONFIRMACAO_MS);
  }

  private limparTemporizador(): void {
    if (temporizador !== null) {
      clearInterval(temporizador);
      temporizador = null;
    }
  }

  pararConfirmacao(): void {
    this.limparTemporizador();
    if (!this.conectado) {
      this.aguardando = false;
      this.loginId = null;
    }
  }

  async concluir(): Promise<boolean> {
    const loginId = this.loginId;
    if (loginId === null) return false;
    if (Date.now() > prazo) {
      this.pararConfirmacao();
      this.erro = 'A autorização expirou. Tente conectar de novo.';
      return false;
    }
    try {
      const estado = await scrobbleComplete(loginId);
      this.aplicarEstado(estado.connected, estado.username ?? null, estado.pending ?? null);
      if (estado.connected) this.erro = null;
      return estado.connected;
    } catch (erro) {
      if (esperaAutorizacao(erro)) return false;
      this.pararConfirmacao();
      this.erro = 'Não foi possível concluir a conexão com o Last.fm.';
      return false;
    }
  }

  async desconectar(): Promise<boolean> {
    if (this.ocupado) return false;
    this.ocupado = true;
    this.erro = null;
    try {
      const estado = await scrobbleLogout();
      this.aplicarEstado(estado.connected, estado.username ?? null, estado.pending ?? null);
      return true;
    } catch {
      this.erro = 'Não foi possível desconectar o Last.fm.';
      return false;
    } finally {
      this.ocupado = false;
    }
  }
}

export const scrobble = new Scrobble();
