<script lang="ts">
  import { onMount } from 'svelte';
  import {
    authAutorizarEmbutido,
    authComplete,
    authCompleteColado,
    authLogin,
    authLogout,
    authStatus,
  } from '../lib/ipc/commands';
  import {
    FLUXO_PADRAO,
    estadoExibido,
    estadoInicial,
    expirou,
    formatarPrazo,
    mensagemDeErro,
    podeAutorizarEmbutido,
    podeCompletar,
    podeCompletarColado,
    podeIniciar,
    podeVerificar,
    segundosRestantes,
    temCampo,
    type EstadoAuth,
    type FluxoAuth,
  } from '../lib/ipc/authFluxo';
  import { iniciarPollDeStatus, type PollDeStatus } from '../lib/ipc/authPoll';
  import type { AuthChallenge } from '../lib/ipc/types';
  import { sessaoAuth } from '../lib/ipc/sessaoAuth.svelte';

  let fluxo = $state<FluxoAuth>(FLUXO_PADRAO);
  let estado = $state<EstadoAuth>('ocioso');
  let desafio = $state<AuthChallenge | null>(null);
  let emitidoEm = $state(0);
  let agora = $state(Date.now());
  let callbackUrl = $state('');
  let mensagem = $state('');
  let ocupada = $state(false);
  let copiado = $state('');
  let esperandoEmbutido = $state(false);

  let relogio: ReturnType<typeof setInterval> | null = null;
  let limpezaCopia: ReturnType<typeof setTimeout> | null = null;
  let poll: PollDeStatus | null = null;
  let acompanhado = 0;
  let embutidaAtual = 0;

  let venceu = $derived(expirou(emitidoEm, desafio, agora));
  let exibicao = $derived(estadoExibido(estado, venceu));
  let restante = $derived(formatarPrazo(segundosRestantes(emitidoEm, desafio, agora)));
  let codigo = $derived(desafio?.userCode ?? '');
  let endereco = $derived(desafio?.verificationUri ?? '');
  let iniciarLiberado = $derived(podeIniciar(estado, ocupada));
  let verificarLiberado = $derived(
    podeVerificar(desafio, ocupada, venceu) && temCampo(codigo),
  );
  let completarLiberado = $derived(
    podeCompletar(fluxo, desafio, callbackUrl, ocupada, venceu),
  );
  let completarColadoLiberado = $derived(
    podeCompletarColado(fluxo, desafio, ocupada, venceu),
  );
  let embutidoLiberado = $derived(podeAutorizarEmbutido(fluxo, desafio, ocupada, venceu));
  let aviso = $derived.by(() => {
    if (exibicao === 'expirado') return 'O código expirou. Gere um novo para continuar.';
    if (mensagem) return mensagem;
    if (exibicao === 'pendente') {
      return fluxo === 'device'
        ? 'Código gerado. Autorize no navegador ou na TV; conferimos a sessão sozinhas.'
        : 'Autorize na janela do app ou no navegador e, se precisar, cole o endereço de retorno.';
    }
    if (exibicao === 'carregando') return 'Aguarde um instante.';
    return '';
  });

  function pararPoll(): void {
    acompanhado += 1;
    if (poll === null) return;
    poll.parar();
    poll = null;
  }

  function acompanharDesafio(atual: AuthChallenge): void {
    pararPoll();
    const marca = acompanhado;
    poll = iniciarPollDeStatus({
      intervaloSegundos: atual.interval,
      consultar: authStatus,
      encerrar: () => marca !== acompanhado || expirou(emitidoEm, desafio, Date.now()),
      aoStatus: (status) => {
        sessaoAuth.aplicar(status);
        if (status.signedIn) {
          pararPoll();
          estado = 'logado';
          desafio = null;
          callbackUrl = '';
          return;
        }
        if (expirou(emitidoEm, desafio, Date.now())) {
          pararPoll();
          estado = 'expirado';
        }
      },
      aoFalhar: (erro) => {
        pararPoll();
        mensagem = mensagemDeErro(erro);
      },
    });
  }

  onMount(() => {
    let ativo = true;
    estado = 'carregando';
    authStatus()
      .then((atual) => {
        if (!ativo) return;
        estado = estadoInicial(atual);
        sessaoAuth.aplicar(atual);
      })
      .catch(() => {
        if (ativo) estado = 'ocioso';
      });
    relogio = setInterval(() => {
      agora = Date.now();
    }, 1000);

    return () => {
      ativo = false;
      pararPoll();
      if (relogio !== null) clearInterval(relogio);
      if (limpezaCopia !== null) clearTimeout(limpezaCopia);
    };
  });

  async function iniciar() {
    if (!iniciarLiberado) return;
    pararPoll();
    ocupada = true;
    mensagem = '';
    copiado = '';
    estado = 'carregando';
    try {
      const resposta = await authLogin({ flow: fluxo });
      const inicio = Date.now();
      desafio = resposta;
      emitidoEm = inicio;
      agora = inicio;
      callbackUrl = '';
      estado = 'pendente';
      if (resposta.flow === 'device') {
        acompanharDesafio(resposta);
      }
    } catch (erro) {
      desafio = null;
      estado = 'erro';
      mensagem = mensagemDeErro(erro);
    } finally {
      ocupada = false;
    }
  }

  async function verificar() {
    if (!verificarLiberado) return;
    ocupada = true;
    mensagem = '';
    try {
      const atual = await authStatus();
      sessaoAuth.aplicar(atual);
      if (atual.signedIn) {
        estado = 'logado';
        desafio = null;
      } else if (expirou(emitidoEm, desafio, Date.now())) {
        estado = 'expirado';
      } else {
        estado = 'pendente';
        mensagem = 'Ainda não vimos a autorização. Conclua no navegador e verifique de novo.';
      }
    } catch (erro) {
      if (expirou(emitidoEm, desafio, Date.now())) {
        estado = 'expirado';
      } else {
        mensagem = mensagemDeErro(erro);
      }
    } finally {
      ocupada = false;
    }
  }

  async function completar() {
    if (!completarLiberado || desafio === null) return;
    ocupada = true;
    mensagem = '';
    try {
      const atual = await authComplete({
        loginId: desafio.loginId,
        callbackUrl: callbackUrl.trim(),
      });
      sessaoAuth.aplicar(atual);
      if (atual.signedIn) {
        estado = 'logado';
        desafio = null;
        callbackUrl = '';
      } else {
        mensagem = 'O TIDAL não confirmou a sessão. Confira o endereço e tente de novo.';
      }
    } catch (erro) {
      if (expirou(emitidoEm, desafio, Date.now())) {
        estado = 'expirado';
      } else {
        mensagem = mensagemDeErro(erro);
      }
    } finally {
      ocupada = false;
    }
  }

  async function completarColado() {
    if (!completarColadoLiberado || desafio === null) return;
    ocupada = true;
    mensagem = '';
    try {
      const atual = await authCompleteColado(desafio.loginId);
      sessaoAuth.aplicar(atual);
      if (atual.signedIn) {
        estado = 'logado';
        desafio = null;
        callbackUrl = '';
      } else {
        mensagem = 'O TIDAL não confirmou a sessão. Confira o endereço e tente de novo.';
      }
    } catch (erro) {
      if (expirou(emitidoEm, desafio, Date.now())) {
        estado = 'expirado';
      } else {
        mensagem = mensagemDeErro(erro);
      }
    } finally {
      ocupada = false;
    }
  }

  async function autorizarEmbutido() {
    if (!embutidoLiberado || desafio === null) return;
    const sessao = ++embutidaAtual;
    const alvo = desafio;
    ocupada = true;
    mensagem = '';
    esperandoEmbutido = true;
    try {
      const atual = await authAutorizarEmbutido({
        loginId: alvo.loginId,
        verificationUri: alvo.verificationUri,
        expiresIn: alvo.expiresIn,
      });
      sessaoAuth.aplicar(atual);
      if (atual.signedIn) {
        estado = 'logado';
        desafio = null;
        callbackUrl = '';
        copiado = '';
        return;
      }
      if (sessao !== embutidaAtual) return;
      mensagem = 'O TIDAL não confirmou a sessão. Confira o endereço e tente de novo.';
    } catch (erro) {
      if (sessao !== embutidaAtual) return;
      if (expirou(emitidoEm, desafio, Date.now())) {
        estado = 'expirado';
      } else {
        mensagem = mensagemDeErro(erro);
      }
    } finally {
      if (sessao === embutidaAtual) {
        esperandoEmbutido = false;
        ocupada = false;
      }
    }
  }

  function cancelarEmbutido() {
    if (!esperandoEmbutido) return;
    embutidaAtual += 1;
    esperandoEmbutido = false;
    ocupada = false;
    mensagem =
      'Espera cancelada. Se a janela de autorização continuar aberta, feche-a ou conclua por ela.';
  }

  async function sair() {
    if (ocupada) return;
    pararPoll();
    ocupada = true;
    mensagem = '';
    try {
      await authLogout();
      sessaoAuth.encerrar();
      estado = 'ocioso';
      desafio = null;
      callbackUrl = '';
      copiado = '';
    } catch (erro) {
      mensagem = mensagemDeErro(erro);
    } finally {
      ocupada = false;
    }
  }

  async function copiar(texto: string, chave: string) {
    if (!temCampo(texto)) return;
    try {
      await navigator.clipboard.writeText(texto);
      mensagem = '';
      copiado = chave;
      if (limpezaCopia !== null) clearTimeout(limpezaCopia);
      limpezaCopia = setTimeout(() => {
        copiado = '';
      }, 2000);
    } catch {
      mensagem = 'Não foi possível copiar. Selecione o texto e copie manualmente.';
    }
  }

  function trocarFluxo(novo: FluxoAuth) {
    if (ocupada || novo === fluxo) return;
    pararPoll();
    fluxo = novo;
    desafio = null;
    callbackUrl = '';
    mensagem = '';
    copiado = '';
    estado = 'ocioso';
  }
</script>

{#snippet seletorFluxo()}
  <div class="fluxo" role="group" aria-label="Modo de autorização">
    <button
      type="button"
      class="opcao"
      aria-pressed={fluxo === 'device'}
      onclick={() => trocarFluxo('device')}
      disabled={estado === 'carregando'}
    >
      Usar código
    </button>
    <button
      type="button"
      class="opcao"
      aria-pressed={fluxo === 'external'}
      onclick={() => trocarFluxo('external')}
      disabled={estado === 'carregando'}
    >
      Autorizar no navegador
    </button>
  </div>
{/snippet}

{#snippet enderecoAutorizacao()}
  <div class="bloco">
    <p class="rotulo">Página de autorização</p>
    {#if temCampo(endereco)}
      <p class="endereco">{endereco}</p>
      <button
        type="button"
        class="botao"
        onclick={() => copiar(endereco, 'endereco')}
        disabled={ocupada}
      >
        {copiado === 'endereco' ? 'Copiado' : 'Copiar endereço'}
      </button>
    {:else}
      <p class="texto">O endereço não veio na resposta. Gere um novo código.</p>
    {/if}
  </div>
{/snippet}

<section class="rota" aria-labelledby="auth-title">
  <h1 id="auth-title" data-focus-key="route-auth" tabindex="-1">Login</h1>

  <div class="cartao" aria-busy={ocupada}>
    {#if exibicao === 'logado'}
      <p class="emblema"><span class="ponto" aria-hidden="true"></span>Sessão ativa</p>
      <p class="texto">
        Você está logada. A sessão fica no cofre do sistema e não passa pelo WebView.
      </p>
      <div class="acoes">
        <button type="button" class="botao" onclick={sair} disabled={ocupada}>
          {ocupada ? 'Saindo…' : 'Sair'}
        </button>
      </div>
    {:else}
      <p class="chamada">
        Ouça em alta fidelidade. Entre com a sua conta TIDAL para salvar, baixar e continuar de
        onde parou.
      </p>

      {#if exibicao === 'pendente' || exibicao === 'expirado'}
        {#if exibicao === 'expirado'}
          <div class="acoes">
            <button
              type="button"
              class="botao primario"
              onclick={iniciar}
              disabled={!iniciarLiberado}
            >
              Gerar novo código
            </button>
          </div>
        {:else}
          {#if fluxo === 'device'}
            <div class="bloco">
              <p class="rotulo">Código</p>
              {#if temCampo(codigo)}
                <p class="codigo">{codigo}</p>
                <button
                  type="button"
                  class="botao"
                  onclick={() => copiar(codigo, 'codigo')}
                  disabled={ocupada}
                >
                  {copiado === 'codigo' ? 'Copiado' : 'Copiar código'}
                </button>
              {:else}
                <p class="texto">O código não veio na resposta. Gere um novo.</p>
              {/if}
            </div>
          {/if}

          {@render enderecoAutorizacao()}

          <p class="prazo">Expira em <span class="contagem">{restante}</span></p>

          {#if fluxo === 'device'}
            <p class="dica">Aguardando autorização. Conferimos a sessão automaticamente.</p>
            <div class="acoes">
              <button
                type="button"
                class="botao primario"
                onclick={verificar}
                disabled={!verificarLiberado}
              >
                {ocupada ? 'Verificando…' : 'Já autorizei — verificar'}
              </button>
              <button
                type="button"
                class="botao fantasma"
                onclick={iniciar}
                disabled={!iniciarLiberado}
              >
                Gerar novo código
              </button>
            </div>
          {:else if esperandoEmbutido}
            <p class="dica">
              Aguardando autorização… Conclua a entrada na janela do TIDAL que abrimos.
            </p>
            <div class="acoes">
              <button type="button" class="botao" onclick={cancelarEmbutido}>Cancelar</button>
            </div>
          {:else}
            <label class="campo">
              <span class="rotulo">Endereço de retorno</span>
              <input
                class="entrada"
                type="url"
                inputmode="url"
                autocomplete="off"
                spellcheck={false}
                placeholder="https://127.0.0.1:8788/callback?…"
                bind:value={callbackUrl}
                disabled={ocupada}
              />
            </label>

            <div class="acoes">
              <button
                type="button"
                class="botao primario"
                onclick={autorizarEmbutido}
                disabled={!embutidoLiberado}
              >
                Autorizar aqui mesmo
              </button>
              <button
                type="button"
                class="botao"
                onclick={completarColado}
                disabled={!completarColadoLiberado}
              >
                {ocupada ? 'Colando…' : 'Colar e completar'}
              </button>
              <button
                type="button"
                class="botao"
                onclick={completar}
                disabled={!completarLiberado}
              >
                {ocupada ? 'Completando…' : 'Completar login'}
              </button>
              <button
                type="button"
                class="botao fantasma"
                onclick={iniciar}
                disabled={!iniciarLiberado}
              >
                Gerar novo código
              </button>
            </div>
          {/if}
        {/if}
      {:else}
        {@render seletorFluxo()}
        <p class="dica">
          {#if fluxo === 'device'}
            Mostramos um código para você autorizar em outro aparelho.
          {:else}
            Autorize aqui mesmo, no navegador ou cole aqui o endereço de retorno.
          {/if}
        </p>
        <div class="acoes">
          <button
            type="button"
            class="botao primario"
            onclick={iniciar}
            disabled={!iniciarLiberado}
          >
            {exibicao === 'carregando' ? 'Aguarde…' : 'Entrar com TIDAL'}
          </button>
        </div>
      {/if}
    {/if}

    <p
      class="aviso"
      aria-live="polite"
      data-tom={exibicao === 'erro' || exibicao === 'expirado' || mensagem ? 'erro' : 'neutro'}
    >
      {aviso}
    </p>
    <span class="tl-visualmente-oculto" aria-live="polite">
      {#if copiado === 'codigo'}Código copiado.{:else if copiado === 'endereco'}Endereço copiado.{/if}
    </span>
  </div>
</section>

<style>
  .rota {
    display: block grid;
    gap: var(--tl-space-lg);
    max-inline-size: 72ch;
  }

  .cartao {
    display: block grid;
    gap: var(--tl-space-lg);
    padding: var(--tl-space-xl);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-xl);
    background-color: color-mix(
      in oklab,
      var(--tl-color-surface) 54%,
      var(--tl-color-background)
    );
  }

  .chamada {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-size);
    text-wrap: pretty;
  }

  .fluxo {
    display: block flex;
    gap: var(--tl-space-xs);
    padding: var(--tl-space-xs);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-pill);
    background-color: var(--tl-color-surface);
  }

  .opcao {
    flex: 1;
    min-block-size: var(--tl-size-control-height-desktop);
    border-radius: var(--tl-radius-pill);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-semibold);

    &:hover {
      color: var(--tl-color-text-primary);
    }

    &[aria-pressed='true'] {
      background-color: var(--tl-color-overlay-selected);
      color: var(--tl-color-text-primary);
    }
  }

  .dica,
  .prazo,
  .texto {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    text-wrap: pretty;
  }

  .bloco {
    display: block grid;
    justify-items: start;
    gap: var(--tl-space-sm);
  }

  .rotulo {
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-label-size);
    font-weight: var(--tl-type-weight-semibold);
    letter-spacing: var(--tl-type-label-tracking);
    text-transform: var(--tl-type-label-transform);
  }

  .codigo {
    color: var(--tl-color-text-primary);
    font-family: var(--tl-font-mono);
    font-size: var(--tl-type-size-heading);
    font-weight: var(--tl-type-weight-bold);
    letter-spacing: var(--tl-type-badge-tracking);
    user-select: all;
  }

  .endereco {
    overflow-wrap: anywhere;
    color: var(--tl-color-text-primary);
    font-family: var(--tl-font-mono);
    font-size: var(--tl-type-caption-size);
    line-height: var(--tl-type-caption-line-height);
  }

  .contagem {
    color: var(--tl-color-text-primary);
    font-family: var(--tl-font-mono);
    font-variant-numeric: var(--tl-type-numeric-variant);
  }

  .campo {
    display: block grid;
    gap: var(--tl-space-xs);
  }

  .entrada {
    min-block-size: var(--tl-size-control-height-desktop);
    padding-inline: var(--tl-space-md);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-background);
    color: var(--tl-color-text-primary);
    font-family: var(--tl-font-mono);
    font-size: var(--tl-type-body-small-size);

    &::placeholder {
      color: var(--tl-color-text-muted);
    }
  }

  .acoes {
    display: block flex;
    flex-wrap: wrap;
    gap: var(--tl-space-sm);
  }

  .botao {
    display: inline flex;
    align-items: center;
    justify-content: center;
    min-block-size: var(--tl-size-control-height-desktop);
    padding-inline: var(--tl-space-md);
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-pill);
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-semibold);

    &:hover:not(:disabled) {
      background-color: var(--tl-color-overlay-hover);
    }

    &:active:not(:disabled) {
      background-color: var(--tl-color-overlay-pressed);
    }

    &:disabled {
      opacity: var(--tl-opacity-disabled);
    }
  }

  .primario {
    border-color: transparent;
    background-color: var(--tl-color-accent);
    color: var(--tl-color-background);

    &:hover:not(:disabled) {
      background-color: var(--tl-color-accent-bright);
    }

    &:active:not(:disabled) {
      background-color: var(--tl-color-accent-pressed);
    }
  }

  .fantasma {
    border-color: transparent;
    color: var(--tl-color-text-secondary);
  }

  .emblema {
    display: inline flex;
    align-items: center;
    gap: var(--tl-space-xs);
    color: var(--tl-color-text-primary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-semibold);
  }

  .ponto {
    inline-size: var(--tl-space-sm);
    block-size: var(--tl-space-sm);
    border-radius: var(--tl-radius-pill);
    background-color: var(--tl-color-accent);
  }

  .aviso {
    min-block-size: 1lh;
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    text-wrap: pretty;

    &[data-tom='erro'] {
      color: var(--tl-color-danger);
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .botao,
    .opcao,
    .entrada {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
