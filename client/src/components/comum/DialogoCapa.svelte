<script module lang="ts">
  export const TIPOS_ACEITOS = ['image/png', 'image/jpeg', 'image/webp'] as const;

  export type TipoAceito = (typeof TIPOS_ACEITOS)[number];

  export function ehImagemAceita(contentType: string | null | undefined): boolean {
    return TIPOS_ACEITOS.some((aceito) => aceito === contentType);
  }

  export function extrairBase64(dataUrl: string): {
    base64: string;
    contentType: string;
  } | null {
    const casamento = /^data:([^;,]+);base64,(.+)$/.exec(dataUrl.trim());
    if (!casamento) return null;
    const [, contentType, base64] = casamento;
    if (!contentType || !base64 || !ehImagemAceita(contentType)) return null;
    return { base64, contentType };
  }
</script>

<script lang="ts">
  import Dialogo from './Dialogo.svelte';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';

  interface Propriedades {
    aberta: boolean;
    imagemAtual?: string | null;
    ocupado: boolean;
    erro: string | null;
    aoConfirmar: (base64: string, contentType: string) => void;
    aoFechar: () => void;
  }

  let {
    aberta,
    imagemAtual = null,
    ocupado,
    erro,
    aoConfirmar,
    aoFechar,
  }: Propriedades = $props();

  const dicio = $derived(dicionarioAtivo());

  let previa = $state<string | null>(null);

  const visual = $derived(previa ?? imagemAtual);

  function aoEscolher(evento: Event): void {
    const alvo = evento.currentTarget;
    if (!(alvo instanceof HTMLInputElement)) return;
    const arquivo = alvo.files?.[0];
    if (!arquivo || !ehImagemAceita(arquivo.type)) return;
    const leitor = new FileReader();
    leitor.onload = () => {
      if (typeof leitor.result === 'string' && extrairBase64(leitor.result)) {
        previa = leitor.result;
      }
    };
    leitor.readAsDataURL(arquivo);
  }

  function confirmar(): void {
    if (ocupado) return;
    if (!previa) return;
    const extraida = extrairBase64(previa);
    if (!extraida) return;
    aoConfirmar(extraida.base64, extraida.contentType);
  }

  function fechar(): void {
    previa = null;
    aoFechar();
  }
</script>

{#if aberta}
  <Dialogo
    titulo={t(dicio, 'playlist.capa.titulo')}
    textoConfirmar={t(dicio, 'playlist.capa.salvar')}
    textoCancelar={t(dicio, 'playlist.capa.cancelar')}
    aoConfirmar={confirmar}
    aoCancelar={fechar}
  >
    <div class="capa">
      {#if visual}
        <img class="previa" src={visual} alt="" />
      {/if}
      <label class="escolha" for="dialogo-capa-arquivo">
        {t(dicio, 'playlist.capa.escolher')}
      </label>
      <input
        id="dialogo-capa-arquivo"
        class="arquivo"
        type="file"
        accept="image/png,image/jpeg,image/webp"
        disabled={ocupado}
        onchange={aoEscolher}
      />
      {#if erro}
        <p class="erro" role="alert">{erro}</p>
      {/if}
    </div>
  </Dialogo>
{/if}

<style>
  .capa {
    display: block grid;
    gap: var(--tl-space-sm);
    justify-items: start;
  }

  .previa {
    inline-size: 100%;
    max-inline-size: var(--tl-size-rail);
    aspect-ratio: 1 / 1;
    border-radius: var(--tl-radius-md);
    object-fit: cover;
  }

  .escolha {
    color: var(--tl-color-text-muted);
    font-size: var(--tl-type-size-micro);
  }

  .arquivo {
    max-inline-size: 100%;
    color: var(--tl-color-text-primary);
  }

  .erro {
    margin: 0;
    color: var(--tl-color-danger);
  }
</style>
