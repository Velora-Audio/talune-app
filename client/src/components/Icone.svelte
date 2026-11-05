<script lang="ts">
  import ArrowLeftToLine from '@lucide/svelte/icons/arrow-left-to-line';
  import ArrowRightToLine from '@lucide/svelte/icons/arrow-right-to-line';
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import Globe from '@lucide/svelte/icons/globe';
  import Bell from '@lucide/svelte/icons/bell';
  import EighthNotes from '@lucide/svelte/icons/eighth-notes';
  import Library from '@lucide/svelte/icons/library';
  import LogIn from '@lucide/svelte/icons/log-in';
  import Settings from '@lucide/svelte/icons/settings';
  import type { Component } from 'svelte';
  import type { NomeIcone } from '../lib/navegacao';

  type NomeGlifo = NomeIcone | 'chevron' | 'recolher' | 'expandir';

  interface Propriedades {
    nome: NomeGlifo;
  }

  const glifos: Record<NomeGlifo, Component> = {
    musica: EighthNotes,
    explorar: Globe,
    feed: Bell,
    biblioteca: Library,
    ajustes: Settings,
    entrar: LogIn,
    chevron: ChevronRight,
    recolher: ArrowLeftToLine,
    expandir: ArrowRightToLine,
  };

  let { nome }: Propriedades = $props();

  const Glifo = $derived(glifos[nome]);
</script>

<span class="icone" aria-hidden="true">
  <Glifo size="100%" strokeWidth={1.7} />
</span>

<style>
  .icone {
    display: block flex;
    flex: none;
    inline-size: calc(var(--tl-space-lg) + var(--tl-space-xs));
    block-size: calc(var(--tl-space-lg) + var(--tl-space-xs));
  }
</style>
