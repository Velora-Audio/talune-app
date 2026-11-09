import { describe, expect, it } from 'vitest';
import { proximoModoRepeticao, rotuloRepeticao } from './repeticao';

describe('repeticao', () => {
  it('cicla desligado → todas → uma → desligado', () => {
    expect(proximoModoRepeticao(null)).toBe('All');
    expect(proximoModoRepeticao('Off')).toBe('All');
    expect(proximoModoRepeticao('All')).toBe('One');
    expect(proximoModoRepeticao('One')).toBe('Off');
  });

  it('modo desconhecido volta ao início do ciclo', () => {
    expect(proximoModoRepeticao('FUTURE')).toBe('All');
  });

  it('nomeia cada modo como o mock', () => {
    expect(rotuloRepeticao(null)).toBe('Repetir: desligado');
    expect(rotuloRepeticao('Off')).toBe('Repetir: desligado');
    expect(rotuloRepeticao('All')).toBe('Repetir: tudo');
    expect(rotuloRepeticao('One')).toBe('Repetir: esta faixa');
  });

  it('usa modos recebidos do hello', () => {
    const modos = ['Off', 'One', 'All'];
    expect(proximoModoRepeticao('Off', modos)).toBe('One');
    expect(proximoModoRepeticao('One', modos)).toBe('All');
    expect(proximoModoRepeticao('All', modos)).toBe('Off');
  });
});
