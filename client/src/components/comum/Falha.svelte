<script lang="ts">
  import Vazio from './Vazio.svelte';
  import { engineIndisponivel } from '../../lib/ipc/falha';
  import { dicionarioAtivo, t } from '../../lib/i18n/index';

  interface Propriedades {
    mensagem: string;
    offline?: boolean;
    titulo?: string | null;
    aoTentarDeNovo?: (() => void) | null;
  }

  let {
    mensagem,
    offline = false,
    titulo = null,
    aoTentarDeNovo = null,
  }: Propriedades = $props();

  const semConexao = $derived(offline || engineIndisponivel(null, mensagem));
  const dicio = $derived(dicionarioAtivo());
  const tituloVisivel = $derived(
    semConexao ? t(dicio, 'falha.engine') : (titulo ?? t(dicio, 'falha.carregar')),
  );
  const acaoRotuloVisivel = $derived(aoTentarDeNovo ? t(dicio, 'tentar-de-novo') : null);
</script>

<div class="falha" role="alert" data-offline={semConexao ? '' : undefined}>
  <Vazio
    tom="erro"
    titulo={tituloVisivel}
    corpo={mensagem}
    acaoRotulo={acaoRotuloVisivel}
    aoAcao={aoTentarDeNovo}
  />
</div>
