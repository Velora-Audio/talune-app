import type { Component } from 'svelte';
import Auth from '../../routes/Auth.svelte';
import Home from '../../routes/Home.svelte';
import Search from '../../routes/Search.svelte';
import Explore from '../../routes/Explore.svelte';
import Feed from '../../routes/Feed.svelte';
import Library from '../../routes/Library.svelte';
import Detail from '../../routes/Detail.svelte';
import ArtistSection from '../../routes/ArtistSection.svelte';
import Queue from '../../routes/Queue.svelte';
import Settings from '../../routes/Settings.svelte';

export const routes: Record<string, Component> = {
  '/': Home,
  '/auth': Auth,
  '/search': Search,
  '/explore': Explore,
  '/feed': Feed,
  '/library': Library,
  '/library/:colecao': Library,
  '/detail/:id': Detail,
  '/artist/:id/:secao': ArtistSection,
  '/queue': Queue,
  '/settings': Settings,
  '/settings/:secao': Settings,
};

export const routePaths = Object.keys(routes);
