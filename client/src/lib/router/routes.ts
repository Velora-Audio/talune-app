import type { Component } from 'svelte';
import Auth from '../../routes/Auth.svelte';
import Home from '../../routes/Home.svelte';
import Search from '../../routes/Search.svelte';
import Explore from '../../routes/Explore.svelte';
import Feed from '../../routes/Feed.svelte';
import Library from '../../routes/Library.svelte';
import LibraryRecentes from '../../routes/LibraryRecentes.svelte';
import LibraryRecenteAlbum from '../../routes/LibraryRecenteAlbum.svelte';
import LibraryHistorico from '../../routes/LibraryHistorico.svelte';
import Mixes from '../../routes/Mixes.svelte';
import Uploads from '../../routes/Uploads.svelte';
import Atividade from '../../routes/Atividade.svelte';
import Detail from '../../routes/Detail.svelte';
import ArtistSection from '../../routes/ArtistSection.svelte';
import ViewAll from '../../routes/ViewAll.svelte';
import Queue from '../../routes/Queue.svelte';
import Settings from '../../routes/Settings.svelte';
import Profile from '../../routes/Profile.svelte';
import Video from '../../routes/Video.svelte';
import Creditos from '../../routes/Creditos.svelte';

export const routes: Record<string, Component> = {
  '/': Home,
  '/auth': Auth,
  '/search': Search,
  '/explore': Explore,
  '/feed': Feed,
  '/library': Library,
  '/library/recentes': LibraryRecentes,
  '/library/recentes/:albumId': LibraryRecenteAlbum,
  '/library/mixes': Mixes,
  '/library/uploads': Uploads,
  '/library/atividade': Atividade,
  '/library/historico': LibraryHistorico,
  '/library/:colecao/tudo': Library,
  '/library/:colecao': Library,
  '/detail/:id': Detail,
  '/artist/:id/:secao': ArtistSection,
  '/view-all': ViewAll,
  '/queue': Queue,
  '/settings': Settings,
  '/settings/:secao': Settings,
  '/profile': Profile,
  '/video/:id': Video,
  '/creditos/:albumId': Creditos,
};

export const routePaths = Object.keys(routes);
