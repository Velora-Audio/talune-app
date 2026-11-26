import { describe, expect, it } from 'vitest';
import {
  acomodarSeek,
  alvoSeekMs,
  criarArmazemSeek,
  limparSeek,
  pedirSeek,
  seekDevido,
  selecionarExibicaoMs,
  selecionarFracao,
  temSeekNaoEnviado,
} from './maquinaSeek';

const DURACAO = 200_000;

function comEnvio(): ReturnType<typeof criarArmazemSeek> {
  const armazem = criarArmazemSeek();
  const acao = pedirSeek(armazem, 0.5, 0, DURACAO, 1_000);
  expect(acao).toEqual({ tipo: 'enviar', segundos: 100 });
  return armazem;
}

describe('maquinaSeek', () => {
  it('pedeSeek: clique no meio envia alvo em segundos', () => {
    const armazem = criarArmazemSeek();
    const acao = pedirSeek(armazem, 0.5, 0, DURACAO, 1_000);

    expect(acao).toEqual({ tipo: 'enviar', segundos: 100 });
    expect(alvoSeekMs(armazem, 1_000)).toBe(100_000);
  });

  it('pedeSeek: eco da posição exibida é ignorado', () => {
    const armazem = criarArmazemSeek();
    const acao = pedirSeek(armazem, 0, 0, DURACAO, 1_000);

    expect(acao).toEqual({ tipo: 'ignorar' });
    expect(alvoSeekMs(armazem, 1_000)).toBeNull();
    expect(temSeekNaoEnviado(armazem)).toBe(false);
  });

  it('pedeSeek: eco do alvo pendente é ignorado', () => {
    const armazem = criarArmazemSeek();
    pedirSeek(armazem, 0.5, 0, DURACAO, 1_000);
    const acao = pedirSeek(armazem, 0.5, 0, DURACAO, 1_100);

    expect(acao).toEqual({ tipo: 'ignorar' });
    expect(alvoSeekMs(armazem, 1_100)).toBe(100_000);
  });

  it('pedeSeek: nova fração com pendente sobrescreve e adia', () => {
    const armazem = comEnvio();
    const acao = pedirSeek(armazem, 0.75, 0, DURACAO, 1_050);

    expect(acao).toEqual({ tipo: 'adiar' });
    expect(temSeekNaoEnviado(armazem)).toBe(true);
    expect(alvoSeekMs(armazem, 1_050)).toBe(150_000);
  });

  it('acomodarSeek: alvo exibido até posição chegar', () => {
    const armazem = comEnvio();

    acomodarSeek(armazem, 40_000);
    expect(alvoSeekMs(armazem, 1_100)).toBe(100_000);

    acomodarSeek(armazem, 99_000);
    expect(alvoSeekMs(armazem, 1_200)).toBeNull();
  });

  it('alvoSeekMs: expira em 2,5 s', () => {
    const armazem = comEnvio();

    expect(alvoSeekMs(armazem, 1_000 + 2_499)).toBe(100_000);
    expect(alvoSeekMs(armazem, 1_000 + 2_500)).toBeNull();
  });

  it('seekDevido: rajada com throttle libera último por flush', () => {
    const armazem = criarArmazemSeek();
    expect(pedirSeek(armazem, 0.5, 0, DURACAO, 1_000)).toEqual({
      tipo: 'enviar',
      segundos: 100,
    });
    expect(pedirSeek(armazem, 0.6, 0, DURACAO, 1_000)).toEqual({ tipo: 'adiar' });
    expect(pedirSeek(armazem, 0.7, 0, DURACAO, 1_000)).toEqual({ tipo: 'adiar' });

    expect(seekDevido(armazem, 1_150)).toBeNull();
    expect(seekDevido(armazem, 1_200)).toBe(140);
    expect(temSeekNaoEnviado(armazem)).toBe(false);
  });

  it('acomodarSeek: pendente não enviado não acomoda', () => {
    const armazem = criarArmazemSeek();
    pedirSeek(armazem, 0.5, 0, DURACAO, 1_000);
    pedirSeek(armazem, 0.6, 0, DURACAO, 1_000);

    acomodarSeek(armazem, 120_000);

    expect(alvoSeekMs(armazem, 1_100)).toBe(120_000);
    expect(temSeekNaoEnviado(armazem)).toBe(true);
  });

  it('pedeSeek: duração zero e fração inválida são ignorados', () => {
    const armazem = criarArmazemSeek();

    expect(pedirSeek(armazem, 0.5, 0, 0, 1_000)).toEqual({ tipo: 'ignorar' });
    expect(pedirSeek(armazem, Number.NaN, 0, DURACAO, 1_000)).toEqual({
      tipo: 'ignorar',
    });
    expect(pedirSeek(armazem, Number.POSITIVE_INFINITY, 0, DURACAO, 1_000)).toEqual({
      tipo: 'ignorar',
    });
    expect(alvoSeekMs(armazem, 1_000)).toBeNull();
  });

  it('pedeSeek: fração acima de 1 limita na faixa', () => {
    const armazem = criarArmazemSeek();
    const acao = pedirSeek(armazem, 3, 0, DURACAO, 1_000);

    expect(acao).toEqual({ tipo: 'enviar', segundos: 200 });
    expect(alvoSeekMs(armazem, 1_000)).toBe(DURACAO);
  });

  it('limparSeek: troca de faixa apaga alvo', () => {
    const armazem = comEnvio();
    limparSeek(armazem);

    expect(alvoSeekMs(armazem, 1_100)).toBeNull();
    expect(temSeekNaoEnviado(armazem)).toBe(false);
  });

  it('selecionarExibicaoMs: mostra alvo até confirmar', () => {
    const armazem = comEnvio();

    expect(selecionarExibicaoMs(armazem, 12_000, DURACAO, 1_100)).toBe(100_000);
    expect(selecionarFracao(100_000, DURACAO)).toBeCloseTo(0.5, 6);
  });

  it('selecionarExibicaoMs: pausa não encolhe duração conhecida', () => {
    const armazem = criarArmazemSeek();

    expect(selecionarExibicaoMs(armazem, 120_000, DURACAO, 2_000)).toBe(120_000);
  });

  it('selecionarExibicaoMs: faixa nova derruba seek pendente', () => {
    const armazem = comEnvio();
    limparSeek(armazem);

    expect(selecionarExibicaoMs(armazem, 0, 180_000, 2_000)).toBe(0);
  });
});
