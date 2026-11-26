import { describe, expect, it } from 'vitest';
import {
  contarItensVisiveis,
  filtrarItens,
  idsVisiveis,
  itemCombina,
  normalizarConfiguracao,
  secaoTemItemVisivel,
  type ItemConfiguracao,
} from './busca';

const itens: ItemConfiguracao[] = [
  {
    id: 'audio.qualidade',
    titulo: 'Qualidade de reprodução',
    descricao: 'Formato entregue pelo engine.',
    secao: 'Áudio',
    palavras: ['lossless', 'hi-res'],
  },
  {
    id: 'capas',
    titulo: 'Capas',
    descricao: 'Qualidade das capas e capas animadas.',
    secao: 'Capas',
    palavras: ['arte', 'animadas'],
  },
  {
    id: 'sobre',
    titulo: 'Sobre',
    descricao: 'Versão do aplicativo.',
    secao: 'Sobre',
    palavras: ['versão'],
  },
];

const itemBitPerfect: ItemConfiguracao = {
  id: 'audio.exclusivo',
  titulo: 'Modo exclusivo',
  descricao: 'Pede a saída exclusiva ao engine.',
  secao: 'Áudio',
  palavras: ['bit-perfect', 'wasapi'],
};

const itemLastfm: ItemConfiguracao = {
  id: 'scrobble.lastfm',
  titulo: 'Last.fm',
  descricao: 'Registra as faixas tocadas.',
  secao: 'Integrações',
  palavras: ['last.fm', 'scrobble'],
};

describe('busca de configurações', () => {
  it('normaliza caixa, acento e espaço', () => {
    expect(normalizarConfiguracao('  ÁUDIO  ')).toBe('audio');
    expect(normalizarConfiguracao('Versão')).toBe('versao');
  });

  it('dobra separadores em espaço e colapsa o resultado', () => {
    expect(normalizarConfiguracao('bit-perfect')).toBe('bit perfect');
    expect(normalizarConfiguracao('last.fm')).toBe('last fm');
    expect(normalizarConfiguracao('audio_qualidade')).toBe('audio qualidade');
    expect(normalizarConfiguracao('a/b')).toBe('a b');
    expect(normalizarConfiguracao('  bit---perfect  ')).toBe('bit perfect');
    expect(normalizarConfiguracao('Áudio   de   saída')).toBe('audio de saida');
  });

  it('casa separadores nos dois lados do termo', () => {
    expect(itemCombina(itemBitPerfect, 'bit perfect')).toBe(true);
    expect(itemCombina(itemBitPerfect, 'bit-perfect')).toBe(true);
    expect(itemCombina(itemBitPerfect, 'bit_perfect')).toBe(true);
    expect(itemCombina(itemLastfm, 'last fm')).toBe(true);
    expect(itemCombina(itemLastfm, 'last.fm')).toBe(true);
    expect(itemCombina(itemLastfm, 'lastfm')).toBe(true);
  });

  it('casa id, título, descrição, seção e palavras', () => {
    expect(itemCombina(itens[0]!, 'audio.qualidade')).toBe(true);
    expect(itemCombina(itens[0]!, 'reprodução')).toBe(true);
    expect(itemCombina(itens[0]!, 'FORMATO')).toBe(true);
    expect(itemCombina(itens[0]!, 'audio')).toBe(true);
    expect(itemCombina(itens[0]!, 'hi res')).toBe(true);
    expect(itemCombina(itens[0]!, 'hi-res')).toBe(true);
  });

  it('termo vazio devolve todos os itens', () => {
    expect(filtrarItens(itens, '')).toHaveLength(3);
    expect(filtrarItens(itens, '   ')).toHaveLength(3);
  });

  it('filtra e devolve os ids visíveis', () => {
    expect(filtrarItens(itens, 'capa').map((item) => item.id)).toEqual(['capas']);
    expect([...idsVisiveis(itens, 'versao')]).toEqual(['sobre']);
    expect(idsVisiveis(itens, 'nada')).toEqual(new Set());
  });

  it('seção sem item visível some', () => {
    expect(secaoTemItemVisivel(['audio.qualidade'], new Set(['audio.qualidade']))).toBe(true);
    expect(secaoTemItemVisivel(['audio.qualidade'], new Set(['capas']))).toBe(false);
  });

  it('conta quantos itens da seção continuam visíveis', () => {
    const visiveis = idsVisiveis(itens, 'capa');

    expect(contarItensVisiveis(['capas'], visiveis)).toBe(1);
    expect(contarItensVisiveis(['audio.qualidade', 'audio.saida'], visiveis)).toBe(0);
    expect(contarItensVisiveis(itens.map((item) => item.id), new Set())).toBe(0);
  });
});
