import { describe, expect, it } from 'vitest';
import { routePaths, routes } from './routes';

const required = [
  '/',
  '/auth',
  '/search',
  '/explore',
  '/feed',
  '/library',
  '/library/recentes',
  '/library/recentes/:albumId',
  '/library/mixes',
  '/library/uploads',
  '/library/atividade',
  '/library/historico',
  '/library/:colecao/tudo',
  '/library/:colecao',
  '/detail/:id',
  '/artist/:id/:secao',
  '/view-all',
  '/queue',
  '/settings',
  '/settings/:secao',
  '/profile',
  '/video/:id',
  '/creditos/:albumId',
];

describe('route contract', () => {
  it('exposes the routes of the shell with collection, recents and artist sections', () => {
    expect([...routePaths].sort()).toEqual([...required].sort());
  });

  it('binds every route to a component', () => {
    for (const path of routePaths) {
      expect(typeof routes[path]).toBe('function');
    }
  });

  it('uses absolute or wildcard paths only', () => {
    for (const path of routePaths) {
      expect(path.startsWith('/') || path.startsWith('*')).toBe(true);
    }
  });

  it('declares recents, recent album and mixes before the collection parameter', () => {
    expect(routePaths.indexOf('/library/recentes')).toBeLessThan(
      routePaths.indexOf('/library/recentes/:albumId'),
    );
    expect(routePaths.indexOf('/library/recentes/:albumId')).toBeLessThan(
      routePaths.indexOf('/library/mixes'),
    );
    expect(routePaths.indexOf('/library/mixes')).toBeLessThan(
      routePaths.indexOf('/library/:colecao/tudo'),
    );
    expect(routePaths.indexOf('/library/historico')).toBeLessThan(
      routePaths.indexOf('/library/:colecao/tudo'),
    );
    expect(routePaths.indexOf('/library/:colecao/tudo')).toBeLessThan(
      routePaths.indexOf('/library/:colecao'),
    );
  });

  it('opens the same listing for the group and its ver-mais address', () => {
    expect(routes['/library/:colecao/tudo']).toBe(routes['/library/:colecao']);
  });
});
