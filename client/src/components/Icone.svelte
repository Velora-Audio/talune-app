<script lang="ts">
  import ArrowLeftToLine from '@lucide/svelte/icons/arrow-left-to-line';
  import ArrowRightToLine from '@lucide/svelte/icons/arrow-right-to-line';
  import Bell from '@lucide/svelte/icons/bell';
  import Captions from '@lucide/svelte/icons/captions';
  import ChevronLeft from '@lucide/svelte/icons/chevron-left';
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import CircleUser from '@lucide/svelte/icons/circle-user';
  import EighthNotes from '@lucide/svelte/icons/eighth-notes';
  import Ellipsis from '@lucide/svelte/icons/ellipsis';
  import Globe from '@lucide/svelte/icons/globe';
  import Heart from '@lucide/svelte/icons/heart';
  import Library from '@lucide/svelte/icons/library';
  import ListMusic from '@lucide/svelte/icons/list-music';
  import Lock from '@lucide/svelte/icons/lock';
  import LogIn from '@lucide/svelte/icons/log-in';
  import MonitorSpeaker from '@lucide/svelte/icons/monitor-speaker';
  import Pause from '@lucide/svelte/icons/pause';
  import Play from '@lucide/svelte/icons/play';
  import Repeat from '@lucide/svelte/icons/repeat';
  import Search from '@lucide/svelte/icons/search';
  import Settings from '@lucide/svelte/icons/settings';
  import Shuffle from '@lucide/svelte/icons/shuffle';
  import SkipBack from '@lucide/svelte/icons/skip-back';
  import TriangleExclamationPoint from '@lucide/svelte/icons/triangle-exclamation-point';
  import SkipForward from '@lucide/svelte/icons/skip-forward';
  import Volume1 from '@lucide/svelte/icons/volume-1';
  import Volume2 from '@lucide/svelte/icons/volume-2';
  import VolumeX from '@lucide/svelte/icons/volume-x';
  import type { Component } from 'svelte';
  import type { NomeIcone } from '../lib/navegacao';

  export type NomeGlifo =
    | NomeIcone
    | 'chevron'
    | 'recolher'
    | 'expandir'
    | 'anterior'
    | 'proxima'
    | 'tocar'
    | 'pausar'
    | 'embaralhar'
    | 'repetir'
    | 'favorito'
    | 'reticencias'
    | 'letra'
    | 'fila'
    | 'dispositivo'
    | 'volume-mudo'
    | 'volume-baixo'
    | 'volume-alto'
    | 'volume-travado'
    | 'voltar'
    | 'avancar'
    | 'buscar'
    | 'aviso'
    | 'conta';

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
    voltar: ChevronLeft,
    avancar: ChevronRight,
    buscar: Search,
    aviso: TriangleExclamationPoint,
    conta: CircleUser,
    recolher: ArrowLeftToLine,
    expandir: ArrowRightToLine,
    anterior: SkipBack,
    proxima: SkipForward,
    tocar: Play,
    pausar: Pause,
    embaralhar: Shuffle,
    repetir: Repeat,
    favorito: Heart,
    reticencias: Ellipsis,
    letra: Captions,
    fila: ListMusic,
    dispositivo: MonitorSpeaker,
    'volume-mudo': VolumeX,
    'volume-baixo': Volume1,
    'volume-alto': Volume2,
    'volume-travado': Lock,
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
