<script lang="ts">
  import { onMount } from 'svelte';
  import {
    authAutorizarEmbutido,
    authCancelarEmbutido,
    authComplete,
    authCompleteColado,
    authLogin,
    authLogout,
    authStatus,
  } from '../lib/ipc/commands';
  import {
    estadoExibido,
    estadoInicial,
    expirou,
    formatarPrazo,
    mensagemDeErro,
    podeAutorizarEmbutido,
    podeCompletar,
    podeCompletarColado,
    podeIniciar,
    segundosRestantes,
    temCampo,
    type EstadoAuth,
  } from '../lib/ipc/authFluxo';
  import type { AuthChallenge } from '../lib/ipc/types';
  import { sessaoAuth } from '../lib/ipc/sessaoAuth.svelte';

  let estado = $state<EstadoAuth>('ocioso');
  let desafio = $state<AuthChallenge | null>(null);
  let emitidoEm = $state(0);
  let agora = $state(Date.now());
  let callbackUrl = $state('');
  let mensagem = $state('');
  let ocupada = $state(false);
  let copiado = $state('');
  let esperandoEmbutido = $state(false);
  let cancelando = $state(false);

  let relogio: ReturnType<typeof setInterval> | null = null;
  let limpezaCopia: ReturnType<typeof setTimeout> | null = null;
  let embutidaAtual = 0;

  let venceu = $derived(expirou(emitidoEm, desafio, agora));
  let exibicao = $derived(estadoExibido(estado, venceu));
  let restante = $derived(formatarPrazo(segundosRestantes(emitidoEm, desafio, agora)));
  let endereco = $derived(desafio?.verificationUri ?? '');
  let iniciarLiberado = $derived(podeIniciar(estado, ocupada));
  let completarLiberado = $derived(
    podeCompletar('external', desafio, callbackUrl, ocupada, venceu),
  );
  let completarColadoLiberado = $derived(
    podeCompletarColado('external', desafio, ocupada, venceu),
  );
  let embutidoLiberado = $derived(podeAutorizarEmbutido('external', desafio, ocupada, venceu));
  let aviso = $derived.by(() => {
    if (exibicao === 'expirado') return 'O código expirou. Gere um novo para continuar.';
    if (mensagem) return mensagem;
    if (exibicao === 'pendente') {
      return 'Autorize na janela do app ou no navegador e, se precisar, cole o endereço de retorno.';
    }
    if (exibicao === 'carregando') return 'Aguarde um instante.';
    return '';
  });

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
        if (relogio !== null) clearInterval(relogio);
      if (limpezaCopia !== null) clearTimeout(limpezaCopia);
    };
  });

  async function iniciar() {
    if (!iniciarLiberado) return;
    ocupada = true;
    mensagem = '';
    copiado = '';
    estado = 'carregando';
    try {
      const resposta = await authLogin({ flow: 'external' });
      const inicio = Date.now();
      desafio = resposta;
      emitidoEm = inicio;
      agora = inicio;
      callbackUrl = '';
      estado = 'pendente';
      await autorizarEmbutido(resposta);
    } catch (erro) {
      desafio = null;
      estado = 'erro';
      mensagem = mensagemDeErro(erro);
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
      sessaoAuth.concluirLogin(atual);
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
      sessaoAuth.concluirLogin(atual);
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

  async function autorizarEmbutido(alvo: AuthChallenge | null = desafio) {
    if (alvo === null) return;
    const sessao = ++embutidaAtual;
    ocupada = true;
    mensagem = '';
    esperandoEmbutido = true;
    try {
      const atual = await authAutorizarEmbutido({
        loginId: alvo.loginId,
        verificationUri: alvo.verificationUri,
        expiresIn: alvo.expiresIn,
      });
      sessaoAuth.concluirLogin(atual);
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

  async function cancelarEmbutido() {
    if (!esperandoEmbutido || cancelando) return;
    cancelando = true;
    try {
      await authCancelarEmbutido();
      embutidaAtual += 1;
      esperandoEmbutido = false;
      ocupada = false;
      mensagem = 'Espera cancelada. Abra a janela de novo ou use o navegador.';
    } catch (erro) {
      mensagem = mensagemDeErro(erro);
    } finally {
      cancelando = false;
    }
  }

  async function sair() {
    if (ocupada) return;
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

</script>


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
  <h1 id="auth-title" class="tl-visualmente-oculto" data-focus-key="route-auth" tabindex="-1">Login</h1>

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
          <p class="prazo">Expira em <span class="contagem">{restante}</span></p>

          {#if esperandoEmbutido}
            <p class="dica">Aguardando autorização… Conclua a entrada na janela do TIDAL.</p>
            <div class="acoes">
              <button
                type="button"
                class="botao"
                onclick={cancelarEmbutido}
                disabled={cancelando}
              >
                {cancelando ? 'Cancelando…' : 'Cancelar'}
              </button>
            </div>
          {:else}
            <div class="acoes">
              <button
                type="button"
                class="botao primario"
                onclick={() => autorizarEmbutido(desafio)}
                disabled={!embutidoLiberado}
              >
                Abrir a janela de novo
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

            <details class="navegador">
              <summary class="resumo">Prefere o navegador?</summary>
              <div class="alternativa">
                {@render enderecoAutorizacao()}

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
                </div>
              </div>
            </details>
          {/if}
        {/if}
      {:else}
        <p class="dica">
          Autorizamos na janela do Talune. Se preferir o navegador, cole o endereço de retorno.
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
      {#if copiado === 'endereco'}Endereço copiado.{/if}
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

  .navegador {
    border: var(--tl-size-hairline) solid var(--tl-color-border);
    border-radius: var(--tl-radius-md);
    background-color: var(--tl-color-surface);
  }

  .resumo {
    padding-block: var(--tl-space-sm);
    padding-inline: var(--tl-space-md);
    color: var(--tl-color-text-secondary);
    font-size: var(--tl-type-body-small-size);
    font-weight: var(--tl-type-weight-semibold);
    cursor: pointer;
  }

  .alternativa {
    display: block grid;
    gap: var(--tl-space-lg);
    padding: var(--tl-space-md);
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
    .entrada {
      transition:
        background-color var(--tl-motion-fast) var(--tl-motion-easing-standard),
        color var(--tl-motion-fast) var(--tl-motion-easing-standard);
    }
  }
</style>
