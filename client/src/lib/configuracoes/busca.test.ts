import { describe, expect, it } from 'vitest';
import {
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

describe('busca de configurações', () => {
  it('normaliza caixa, acento e espaço', () => {
    expect(normalizarConfiguracao('  ÁUDIO  ')).toBe('audio');
    expect(normalizarConfiguracao('Versão')).toBe('versao');
  });

  it('casa id, título, descrição, seção e palavras', () => {
    expect(itemCombina(itens[0]!, 'audio.qualidade')).toBe(true);
    expect(itemCombina(itens[0]!, 'reprodução')).toBe(true);
    expect(itemCombina(itens[0]!, 'FORMATO')).toBe(true);
    expect(itemCombina(itens[0]!, 'audio')).toBe(true);
    expect(itemCombina(itens[0]!, 'hi res')).toBe(false);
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
});
