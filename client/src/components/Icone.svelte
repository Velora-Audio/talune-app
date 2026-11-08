<script lang="ts">
  import ArrowLeftToLine from '@lucide/svelte/icons/arrow-left-to-line';
  import ArrowRightFromLine from '@lucide/svelte/icons/arrow-right-from-line';
  import Bell from '@lucide/svelte/icons/bell';
  import Captions from '@lucide/svelte/icons/captions';
  import Check from '@lucide/svelte/icons/check';
  import ChevronLeft from '@lucide/svelte/icons/chevron-left';
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import CircleUser from '@lucide/svelte/icons/circle-user';
  import Copy from '@lucide/svelte/icons/copy';
  import EighthNotes from '@lucide/svelte/icons/eighth-notes';
  import Ellipsis from '@lucide/svelte/icons/ellipsis';
  import Globe from '@lucide/svelte/icons/globe';
  import Heart from '@lucide/svelte/icons/heart';
  import Library from '@lucide/svelte/icons/library';
  import ListMusic from '@lucide/svelte/icons/list-music';
  import Lock from '@lucide/svelte/icons/lock';
  import LogIn from '@lucide/svelte/icons/log-in';
  import Menu from '@lucide/svelte/icons/menu';
  import Minus from '@lucide/svelte/icons/minus';
  import MonitorSpeaker from '@lucide/svelte/icons/monitor-speaker';
  import Pause from '@lucide/svelte/icons/pause';
  import Play from '@lucide/svelte/icons/play';
  import Plus from '@lucide/svelte/icons/plus';
  import Repeat from '@lucide/svelte/icons/repeat';
  import Search from '@lucide/svelte/icons/search';
  import Settings from '@lucide/svelte/icons/settings';
  import Shuffle from '@lucide/svelte/icons/shuffle';
  import SkipBack from '@lucide/svelte/icons/skip-back';
  import TriangleExclamationPoint from '@lucide/svelte/icons/triangle-exclamation-point';
  import SkipForward from '@lucide/svelte/icons/skip-forward';
  import Square from '@lucide/svelte/icons/square';
  import SquareLetterE from '@lucide/svelte/icons/square-letter-e';
  import Volume1 from '@lucide/svelte/icons/volume-1';
  import Volume2 from '@lucide/svelte/icons/volume-2';
  import VolumeX from '@lucide/svelte/icons/volume-x';
  import X from '@lucide/svelte/icons/x';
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
    | 'conta'
    | 'menu'
    | 'minimizar'
    | 'maximizar'
    | 'restaurar'
    | 'fechar'
    | 'adicionar'
    | 'confirmado'
    | 'explicito';

  interface Propriedades {
    nome: NomeGlifo;
    tamanho?: 'padrao' | 'medio' | 'pequeno';
    preenchido?: boolean;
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
    expandir: ArrowRightFromLine,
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
    menu: Menu,
    minimizar: Minus,
    maximizar: Square,
    restaurar: Copy,
    fechar: X,
    adicionar: Plus,
    confirmado: Check,
    explicito: SquareLetterE,
  };

  let { nome, tamanho = 'padrao', preenchido = false }: Propriedades = $props();

  const Glifo = $derived(glifos[nome]);
</script>

<span class="icone" data-tamanho={tamanho} data-preenchido={preenchido ? '' : undefined} aria-hidden="true">
  <Glifo size="100%" strokeWidth={1.5} fill={preenchido ? 'currentColor' : 'none'} />
</span>

<style>
  .icone {
    display: block flex;
    flex: none;
    inline-size: var(--tl-space-lg);
    block-size: var(--tl-space-lg);

    &[data-tamanho='medio'] {
      inline-size: calc(var(--tl-space-lg) + var(--tl-space-xxs));
      block-size: calc(var(--tl-space-lg) + var(--tl-space-xxs));
    }

    &[data-tamanho='pequeno'] {
      inline-size: var(--tl-space-lg);
      block-size: var(--tl-space-lg);
    }
  }
</style>
