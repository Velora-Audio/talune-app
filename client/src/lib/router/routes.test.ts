import { describe, expect, it } from 'vitest';
import { routePaths, routes } from './routes';

const required = [
  '/',
  '/auth',
  '/search',
  '/feed',
  '/library',
  '/detail/:id',
  '/artist/:id/:secao',
  '/queue',
  '/settings',
];

describe('route contract', () => {
  it('exposes the nine routes of the 0.1 shell', () => {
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
});
