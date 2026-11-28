import { describe, expect, it } from 'vitest';
import { rolarAoTopoSeMudouRota } from './rolagem';

describe('rolarAoTopoSeMudouRota', () => {
  it('muda de rota rola ao topo; só a querystring mudar não rola', () => {
    expect(rolarAoTopoSeMudouRota('/home', '/search')).toBe(true);
    expect(rolarAoTopoSeMudouRota('/search', '/search')).toBe(false);
    expect(rolarAoTopoSeMudouRota('/home', '/search', true)).toBe(false);
  });
});
