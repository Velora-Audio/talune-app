<script lang="ts">
  import { dicionarioAtivo, t } from '../../lib/i18n/index';
  import { salvos } from '../../lib/salvos.svelte';
  import { getTocador } from '../../lib/tocador/Tocador.svelte';
  import BotaoIcone from './BotaoIcone.svelte';

  const tocador = getTocador();
  const dicio = $derived(dicionarioAtivo());
  const vazio = $derived(tocador.faixaId === '');
  const base = $derived(tocador.salvaFaixa);
  const salva = $derived(salvos.estado('track', tocador.faixaId, base));
  const pendente = $derived(salvos.pendente('track', tocador.faixaId));
</script>

<BotaoIcone
  rotulo={salva ? t(dicio, 'player.remover-favoritos') : t(dicio, 'player.favoritar-faixa')}
  nome="favorito"
  foco="tocador-favorito"
  pressionado={salva}
  acento={salva}
  desabilitado={vazio || pendente}
  motivo={vazio ? t(dicio, 'player.nada-tocando') : undefined}
  aoAcionar={() => void salvos.alternar('track', tocador.faixaId, base)}
/>
