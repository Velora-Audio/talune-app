<script lang="ts">
  import { onMount } from 'svelte';
  import {
    authAbrirNavegador,
    authAutorizarEmbutido,
    authCancelarEmbutido,
    authComplete,
    authCompleteColado,
    authLogin,
    authLogout,
    authStatus,
  } from '../lib/ipc/commands';
  import {
    FLUXO_PADRAO,
    enderecoAutorizacaoDevice,
    estadoExibido,
    estadoInicial,
    expirou,
    formatarPrazo,
    intervaloSonda,
    mensagemDeErro,
    podeAutorizarEmbutido,
    podeCancelarDispositivo,
    podeCompletar,
    podeCompletarColado,
    podeDispositivo,
    podeIniciar,
    segundosRestantes,
    temCampo,
    type EstadoAuth,
    type FluxoAuth,
  } from '../lib/ipc/authFluxo';
  import type { AuthChallenge } from '../lib/ipc/types';
  import { sessaoAuth } from '../lib/ipc/sessaoAuth.svelte';
  import { dicionarioAtivo, t } from '../lib/i18n/index';

  const dicio = $derived(dicionarioAtivo());

  let estado = $state<EstadoAuth>('ocioso');
  let fluxo = $state<FluxoAuth>(FLUXO_PADRAO);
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
  let sondagem: ReturnType<typeof setInterval> | null = null;
  let sondaAtual = 0;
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
  let codigo = $derived(desafio?.userCode ?? '');
  let dispositivoAtivo = $derived(
    fluxo === 'device' && desafio !== null && temCampo(codigo),
  );
  let abrirDeviceLiberado = $derived(podeDispositivo(fluxo, desafio, ocupada, venceu));
  let cancelarDeviceLiberado = $derived(
    podeCancelarDispositivo(fluxo, desafio, ocupada, venceu),
  );
  let aviso = $derived.by(() => {
    if (exibicao === 'expirado') return t(dicio, 'auth.aviso.expirado');
    if (mensagem) return mensagem;
    if (exibicao === 'pendente') return t(dicio, 'auth.aviso.pendente');
    if (exibicao === 'carregando') return t(dicio, 'auth.aviso.carregando');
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
      pararSonda();
        if (relogio !== null) clearInterval(relogio);
      if (limpezaCopia !== null) clearTimeout(limpezaCopia);
    };
  });

  function pararSonda() {
    if (sondagem !== null) {
      clearInterval(sondagem);
      sondagem = null;
    }
    sondaAtual += 1;
  }

  function programarSonda() {
    pararSonda();
    const sessao = sondaAtual;
    const esperaMs = intervaloSonda(desafio) * 1000;

    sondagem = setInterval(async () => {
      if (sessao !== sondaAtual) return;
      if (expirou(emitidoEm, desafio, Date.now())) {
        pararSonda();
        estado = 'expirado';
        return;
      }
      try {
        const atual = await authStatus();
        if (sessao !== sondaAtual) return;
        if (atual.signedIn) {
          pararSonda();
          sessaoAuth.concluirLogin(atual);
          estado = 'logado';
          desafio = null;
          callbackUrl = '';
          copiado = '';
        }
      } catch {
        // Transitório: mantém a sonda até expirar ou cancelar.
      }
    }, esperaMs);
  }

  async function iniciarDevice() {
    if (!iniciarLiberado) return;
    pararSonda();
    ocupada = true;
    mensagem = '';
    copiado = '';
    estado = 'carregando';
    fluxo = 'device';
    try {
      const resposta = await authLogin({ flow: 'device' });
      const inicio = Date.now();
      desafio = resposta;
      emitidoEm = inicio;
      agora = inicio;
      callbackUrl = '';
      estado = 'pendente';
      try {
        await authAbrirNavegador({
          verificationUri: resposta.verificationUriComplete ?? resposta.verificationUri,
        });
      } catch {
        // A pessoa abre pela tecla; a sonda segue até expirar ou cancelar.
      }
      programarSonda();
    } catch (erro) {
      desafio = null;
      estado = 'erro';
      mensagem = mensagemDeErro(erro);
    } finally {
      ocupada = false;
    }
  }

  async function abrirPaginaDevice() {
    if (!abrirDeviceLiberado || desafio === null) return;
    ocupada = true;
    mensagem = '';
    try {
      await authAbrirNavegador({ verificationUri: enderecoAutorizacaoDevice(desafio) });
    } catch (erro) {
      mensagem = mensagemDeErro(erro);
    } finally {
      ocupada = false;
    }
  }

  function cancelarDevice() {
    if (!cancelarDeviceLiberado) return;
    pararSonda();
    desafio = null;
    callbackUrl = '';
    copiado = '';
    estado = 'ocioso';
    mensagem = t(dicio, 'auth.codigo.cancelada');
  }

  function reiniciar() {
    if (fluxo === 'device') void iniciarDevice();
    else void iniciar();
  }

  async function iniciar() {
    if (!iniciarLiberado) return;
    pararSonda();
    ocupada = true;
    mensagem = '';
    copiado = '';
    estado = 'carregando';
    fluxo = 'external';
    try {
      const resposta = await authLogin({ flow: 'external' });
      const inicio = Date.now();
      desafio = resposta;
      emitidoEm = inicio;
      agora = inicio;
      callbackUrl = '';
      estado = 'pendente';
      try {
        await authAbrirNavegador({ verificationUri: resposta.verificationUri });
      } catch {
        await autorizarEmbutido(resposta);
      }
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
        mensagem = t(dicio, 'auth.erro.sessao');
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
        mensagem = t(dicio, 'auth.erro.sessao');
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
      mensagem = t(dicio, 'auth.erro.sessao');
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
      mensagem = t(dicio, 'auth.aviso.cancelada');
    } catch (erro) {
      mensagem = mensagemDeErro(erro);
    } finally {
      cancelando = false;
    }
  }

  async function sair() {
    if (ocupada) return;
    pararSonda();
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
      mensagem = t(dicio, 'auth.erro.copia');
    }
  }

</script>


{#snippet enderecoAutorizacao()}
  <div class="bloco">
    <p class="rotulo">{t(dicio, 'auth.endereco.rotulo')}</p>
    {#if temCampo(endereco)}
      <p class="endereco">{endereco}</p>
      <button
        type="button"
        class="botao"
        onclick={() => copiar(endereco, 'endereco')}
        disabled={ocupada}
      >
        {copiado === 'endereco' ? t(dicio, 'auth.endereco.copiado') : t(dicio, 'auth.endereco.copiar')}
      </button>
    {:else}
      <p class="texto">{t(dicio, 'auth.endereco.ausente')}</p>
    {/if}
  </div>
{/snippet}

<section class="rota" aria-labelledby="auth-title">
  <h1 id="auth-title" class="tl-visualmente-oculto" data-focus-key="route-auth" tabindex="-1">{t(dicio, 'auth.titulo')}</h1>

  <div class="cartao" aria-busy={ocupada}>
    {#if exibicao === 'logado'}
      <p class="emblema"><span class="ponto" aria-hidden="true"></span>{t(dicio, 'auth.sessao.ativa')}</p>
      <p class="texto">
        {t(dicio, 'auth.sessao.texto')}
      </p>
      <div class="acoes">
        <button type="button" class="botao" onclick={sair} disabled={ocupada}>
          {ocupada ? t(dicio, 'auth.saindo') : t(dicio, 'sair')}
        </button>
      </div>
    {:else}
      <p class="chamada">
        {t(dicio, 'auth.chamada')}
      </p>

      {#if exibicao === 'pendente' || exibicao === 'expirado'}
        {#if exibicao === 'expirado'}
          <div class="acoes">
            <button
              type="button"
              class="botao primario"
              onclick={reiniciar}
              disabled={!iniciarLiberado}
            >
              {t(dicio, 'auth.novo.codigo')}
            </button>
          </div>
        {:else}
          <p class="prazo">{t(dicio, 'auth.prazo.rotulo')} <span class="contagem">{restante}</span></p>

          {#if dispositivoAtivo}
            <div class="bloco">
              <p class="rotulo">{t(dicio, 'auth.codigo.rotulo')}</p>
              <p class="codigo">{codigo}</p>
              <button
                type="button"
                class="botao"
                onclick={() => copiar(codigo, 'codigo')}
                disabled={ocupada}
              >
                {copiado === 'codigo' ? t(dicio, 'auth.codigo.copiado') : t(dicio, 'auth.codigo.copiar')}
              </button>
            </div>
            <p class="dica">{t(dicio, 'auth.codigo.aguardando')}</p>
            <div class="acoes">
              <button
                type="button"
                class="botao primario"
                onclick={abrirPaginaDevice}
                disabled={!abrirDeviceLiberado}
              >
                {t(dicio, 'auth.codigo.abrir')}
              </button>
              <button
                type="button"
                class="botao fantasma"
                onclick={cancelarDevice}
                disabled={!cancelarDeviceLiberado}
              >
                {t(dicio, 'auth.cancelar')}
              </button>
            </div>
          {:else if esperandoEmbutido}
            <p class="dica">{t(dicio, 'auth.aguardando')}</p>
            <div class="acoes">
              <button
                type="button"
                class="botao"
                onclick={cancelarEmbutido}
                disabled={cancelando}
              >
                {cancelando ? t(dicio, 'auth.cancelando') : t(dicio, 'auth.cancelar')}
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
                {t(dicio, 'auth.reabrir')}
              </button>
              <button
                type="button"
                class="botao fantasma"
                onclick={iniciar}
                disabled={!iniciarLiberado}
              >
                {t(dicio, 'auth.novo.codigo')}
              </button>
            </div>

            <details class="navegador">
              <summary class="resumo">{t(dicio, 'auth.navegador.resumo')}</summary>
              <div class="alternativa">
                {@render enderecoAutorizacao()}

                <label class="campo">
                  <span class="rotulo">{t(dicio, 'auth.retorno.rotulo')}</span>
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
                    {ocupada ? t(dicio, 'auth.colando') : t(dicio, 'auth.colar')}
                  </button>
                  <button
                    type="button"
                    class="botao"
                    onclick={completar}
                    disabled={!completarLiberado}
                  >
                    {ocupada ? t(dicio, 'auth.completando') : t(dicio, 'auth.completar')}
                  </button>
                </div>
              </div>
            </details>
          {/if}
        {/if}
      {:else}
        <p class="dica">
          {t(dicio, 'auth.codigo.dica')}
        </p>
        <div class="acoes">
          <button
            type="button"
            class="botao primario"
            onclick={iniciarDevice}
            disabled={!iniciarLiberado}
          >
            {exibicao === 'carregando' ? t(dicio, 'auth.aguarde') : t(dicio, 'auth.codigo.entrar')}
          </button>
        </div>
        <details class="navegador">
          <summary class="resumo">{t(dicio, 'auth.outro.resumo')}</summary>
          <div class="alternativa">
            <p class="dica">
              {t(dicio, 'auth.dica.navegador')}
            </p>
            <div class="acoes">
              <button
                type="button"
                class="botao"
                onclick={iniciar}
                disabled={!iniciarLiberado}
              >
                {t(dicio, 'entrar-tidal')}
              </button>
            </div>
          </div>
        </details>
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
      {#if copiado === 'endereco'}{t(dicio, 'auth.copiado.anuncio')}{:else if copiado === 'codigo'}{t(dicio, 'auth.codigo.copiado.anuncio')}{/if}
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

  .codigo {
    overflow-wrap: anywhere;
    color: var(--tl-color-text-primary);
    font-family: var(--tl-font-mono);
    font-size: var(--tl-type-size-title);
    font-weight: 700;
    letter-spacing: var(--tl-type-label-tracking);
    line-height: 1.2;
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
