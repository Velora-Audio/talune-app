import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { barraLateral } from '../../lib/barraLateral.svelte';
import PastaArvore, {
  analisarCargaArrastada,
  cargaParaTexto,
  idFaixaNumerico,
} from './PastaArvore.svelte';

const fonte = readFileSync(new URL('./PastaArvore.svelte', import.meta.url), 'utf8');

const pastas = [
  { id: 'p1', name: 'Treino', playlistIds: ['pl1', 'pl2'] },
  { id: 'p2', name: 'Foco', playlistIds: [] },
];

const nomes = { pl1: 'Corrida', pl2: 'Yoga' } as Record<string, string>;

function props(extra: Record<string, unknown> = {}) {
  return {
    pastas,
    nomesPlaylists: nomes,
    carregando: false,
    erro: null,
    aoCriar: vi.fn(),
    aoApagar: vi.fn(),
    aoRenomear: vi.fn(),
    aoMoverPlaylist: vi.fn(),
    aoRecarregar: vi.fn(),
    ...extra,
  };
}

beforeEach(() => {
  barraLateral.definirConta('visitante');
});

describe('carga arrastada', () => {
  it('serializa e analisa faixa, playlist e reordem', () => {
    expect(analisarCargaArrastada(cargaParaTexto({ tipo: 'faixa', id: 't1' }))).toEqual({
      tipo: 'faixa',
      id: 't1',
    });
    expect(analisarCargaArrastada(cargaParaTexto({ tipo: 'playlist', id: 'pl1' }))).toEqual({
      tipo: 'playlist',
      id: 'pl1',
    });
    expect(analisarCargaArrastada(cargaParaTexto({ tipo: 'reordem', id: 't2' }))).toEqual({
      tipo: 'reordem',
      id: 't2',
    });
  });

  it('rejeita carga estranha sem quebrar', () => {
    expect(analisarCargaArrastada(null)).toBeNull();
    expect(analisarCargaArrastada('')).toBeNull();
    expect(analisarCargaArrastada('lixo')).toBeNull();
    expect(analisarCargaArrastada('{"tipo":"nave","id":"x"}')).toBeNull();
    expect(analisarCargaArrastada('{"tipo":"faixa"}')).toBeNull();
  });

  it('só aceita id de faixa numérico do core', () => {
    expect(idFaixaNumerico('568804359')).toBe(568804359);
    expect(idFaixaNumerico('abc')).toBeNull();
    expect(idFaixaNumerico('')).toBeNull();
  });
});

describe('árvore de pastas', () => {
  it('lista pastas fechadas com contagem de playlists', () => {
    const { body } = render(PastaArvore, { props: props() });

    expect(body).toContain('Treino');
    expect(body).toContain('Foco');
    expect(body).not.toContain('Corrida');
    expect(body).toContain('aria-expanded="false"');
  });

  it('expande a pasta e mostra os nomes das playlists', () => {
    barraLateral.alternarPasta('p1');
    const { body } = render(PastaArvore, { props: props() });

    expect(body).toContain('Corrida');
    expect(body).toContain('Yoga');
    expect(body).toContain('aria-expanded="true"');
  });

  it('mostra esqueleto carregando e falha com retry', () => {
    const { body: loading } = render(PastaArvore, { props: props({ carregando: true, pastas: [] }) });
    expect(loading).toContain('role="status"');

    const { body: falha } = render(PastaArvore, { props: props({ erro: 'caiu', pastas: [] }) });
    expect(falha).toContain('caiu');
    expect(falha).toContain('Tentar de novo');
  });

  it('vazia explica sem dado simulado', () => {
    const { body } = render(PastaArvore, { props: props({ pastas: [] }) });

    expect(body).toContain('Nenhuma pasta ainda. Crie uma para organizar as playlists.');
    expect(body).not.toContain('Treino');
  });

  it('pastas são alvos de drop com indicador de alvo', () => {
    expect(fonte).toContain('ondrop');
    expect(fonte).toContain('ondragover');
    expect(fonte).toContain('data-alvo');
    expect(fonte).toContain('dnd.soltar-pasta');
  });

  it('oferece criar, renomear e apagar por pasta', () => {
    const { body } = render(PastaArvore, { props: props() });

    expect(body).toContain('Nova pasta');
    expect(body).toContain('Apagar pasta');
    expect(fonte).toContain('pastas.nome');
  });

  it('usa só tokens no estilo', () => {
    const css = fonte.slice(fonte.indexOf('<style>'));
    expect(css).not.toMatch(/#(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{6})\b/);
    expect(css).not.toMatch(/\dpx/);
  });
});
