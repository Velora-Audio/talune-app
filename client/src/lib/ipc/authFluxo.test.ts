import { describe, expect, it } from 'vitest';
import {
  enderecoAutorizacaoDevice,
  estadoExibido,
  estadoInicial,
  expirou,
  formatarPrazo,
  intervaloSonda,
  mensagemDeErro,
  podeAutorizarEmbutido,
  podeCancelarDispositivo,
  podeCompletar,
  podeCompletarColado,
  podeDispositivo,
  podeIniciar,
  podeVerificar,
  segundosRestantes,
  temCampo,
} from './authFluxo';
import type { AuthChallenge } from './types';

function desafio(ajustes: Partial<AuthChallenge> = {}): AuthChallenge {
  return {
    loginId: 'login-1',
    flow: 'device',
    userCode: 'ABCDE',
    verificationUri: 'https://login.tidal.com/authorize',
    verificationUriComplete: null,
    expiresIn: 300,
    interval: 5,
    ...ajustes,
  };
}

describe('estado da tela de auth', () => {
  it('começa logado só quando o shell informa sessão', () => {
    expect(estadoInicial({ signedIn: true, displayName: null })).toBe('logado');
    expect(estadoInicial({ signedIn: false, displayName: null })).toBe('ocioso');
  });

  it('expira no instante do prazo e nunca sem desafio', () => {
    const emitidoEm = 1_000;

    expect(expirou(emitidoEm, null, 9_999_999)).toBe(false);
    expect(expirou(emitidoEm, desafio(), emitidoEm + 299_999)).toBe(false);
    expect(expirou(emitidoEm, desafio(), emitidoEm + 300_000)).toBe(true);
    expect(expirou(emitidoEm, desafio({ expiresIn: 0 }), emitidoEm)).toBe(true);
  });

  it('conta o prazo para baixo e nunca passa de zero', () => {
    const emitidoEm = 1_000;

    expect(segundosRestantes(emitidoEm, null, 1_000)).toBe(0);
    expect(segundosRestantes(emitidoEm, desafio(), emitidoEm)).toBe(300);
    expect(segundosRestantes(emitidoEm, desafio(), emitidoEm + 1_000)).toBe(299);
    expect(segundosRestantes(emitidoEm, desafio(), emitidoEm + 900_000)).toBe(0);
  });

  it('formata o prazo em minutos e segundos', () => {
    expect(formatarPrazo(300)).toBe('5:00');
    expect(formatarPrazo(59)).toBe('0:59');
    expect(formatarPrazo(0)).toBe('0:00');
    expect(formatarPrazo(3_600)).toBe('60:00');
    expect(formatarPrazo(-5)).toBe('0:00');
  });

  it('exibe expirado quando o prazo venceu durante o desafio', () => {
    expect(estadoExibido('pendente', true)).toBe('expirado');
    expect(estadoExibido('pendente', false)).toBe('pendente');
    expect(estadoExibido('logado', true)).toBe('logado');
    expect(estadoExibido('ocioso', true)).toBe('ocioso');
  });

  it('permite iniciar fora de carregando e de logado', () => {
    expect(podeIniciar('ocioso', false)).toBe(true);
    expect(podeIniciar('erro', false)).toBe(true);
    expect(podeIniciar('expirado', false)).toBe(true);
    expect(podeIniciar('pendente', false)).toBe(true);
    expect(podeIniciar('carregando', false)).toBe(false);
    expect(podeIniciar('logado', false)).toBe(false);
    expect(podeIniciar('ocioso', true)).toBe(false);
  });

  it('só verifica com desafio vivo e sem chamada em curso', () => {
    expect(podeVerificar(desafio(), false, false)).toBe(true);
    expect(podeVerificar(null, false, false)).toBe(false);
    expect(podeVerificar(desafio(), true, false)).toBe(false);
    expect(podeVerificar(desafio(), false, true)).toBe(false);
    expect(podeVerificar(desafio({ verificationUri: '' }), false, false)).toBe(false);
  });

  it('completar colado só exige desafio vivo de fluxo external', () => {
    expect(podeCompletarColado('external', desafio(), false, false)).toBe(true);
    expect(podeCompletarColado('device', desafio(), false, false)).toBe(false);
    expect(podeCompletarColado('external', null, false, false)).toBe(false);
    expect(podeCompletarColado('external', desafio({ loginId: '' }), false, false)).toBe(false);
    expect(podeCompletarColado('external', desafio({ verificationUri: '' }), false, false)).toBe(
      false,
    );
    expect(podeCompletarColado('external', desafio(), true, false)).toBe(false);
    expect(podeCompletarColado('external', desafio(), false, true)).toBe(false);
  });

  it('campo de retorno ausente desabilita completar', () => {
    expect(podeCompletar('external', desafio(), 'https://127.0.0.1/cb?code=x', false, false)).toBe(
      true,
    );
    expect(podeCompletar('external', desafio(), '', false, false)).toBe(false);
    expect(podeCompletar('external', desafio(), '   ', false, false)).toBe(false);
    expect(podeCompletar('device', desafio(), 'https://127.0.0.1/cb?code=x', false, false)).toBe(
      false,
    );
    expect(podeCompletar('external', null, 'https://127.0.0.1/cb?code=x', false, false)).toBe(false);
    expect(podeCompletar('external', desafio(), 'https://127.0.0.1/cb?code=x', true, false)).toBe(
      false,
    );
    expect(podeCompletar('external', desafio(), 'https://127.0.0.1/cb?code=x', false, true)).toBe(
      false,
    );
    expect(podeCompletar('external', desafio({ loginId: '' }), 'https://127.0.0.1/cb', false, false)).toBe(
      false,
    );
    expect(
      podeCompletar('external', desafio({ verificationUri: '' }), 'https://127.0.0.1/cb', false, false),
    ).toBe(false);
  });

  it('sonda no intervalo do desafio e cai em 5 s quando ausente', () => {
    expect(intervaloSonda(desafio())).toBe(5);
    expect(intervaloSonda(desafio({ interval: 9 }))).toBe(9);
    expect(intervaloSonda(desafio({ interval: 0 }))).toBe(5);
    expect(intervaloSonda(null)).toBe(5);
  });

  it('prefere o endereço completo do device e nunca estoura sem desafio', () => {
    expect(enderecoAutorizacaoDevice(null)).toBe('');
    expect(enderecoAutorizacaoDevice(desafio())).toBe('https://login.tidal.com/authorize');
    expect(
      enderecoAutorizacaoDevice(
        desafio({ verificationUriComplete: 'https://login.tidal.com/device/ABCDE' }),
      ),
    ).toBe('https://login.tidal.com/device/ABCDE');
    expect(
      enderecoAutorizacaoDevice(desafio({ verificationUriComplete: '   ' })),
    ).toBe('https://login.tidal.com/authorize');
  });

  it('device code só abre com código, endereço vivo e sem chamada em curso', () => {
    expect(podeDispositivo('device', desafio(), false, false)).toBe(true);
    expect(podeDispositivo('external', desafio(), false, false)).toBe(false);
    expect(podeDispositivo('device', null, false, false)).toBe(false);
    expect(podeDispositivo('device', desafio({ userCode: '  ' }), false, false)).toBe(false);
    expect(
      podeDispositivo('device', desafio({ verificationUri: '', verificationUriComplete: null }), false, false),
    ).toBe(false);
    expect(podeDispositivo('device', desafio(), true, false)).toBe(false);
    expect(podeDispositivo('device', desafio(), false, true)).toBe(false);
  });

  it('cancelar a sonda só com device vivo e sem chamada em curso', () => {
    expect(podeCancelarDispositivo('device', desafio(), false, false)).toBe(true);
    expect(podeCancelarDispositivo('external', desafio(), false, false)).toBe(false);
    expect(podeCancelarDispositivo('device', null, false, false)).toBe(false);
    expect(podeCancelarDispositivo('device', desafio({ loginId: '' }), false, false)).toBe(false);
    expect(podeCancelarDispositivo('device', desafio(), true, false)).toBe(false);
    expect(podeCancelarDispositivo('device', desafio(), false, true)).toBe(false);
  });

  it('reconhece campo presente para exibir controle', () => {
    expect(temCampo('ABCDE')).toBe(true);
    expect(temCampo('')).toBe(false);
    expect(temCampo('   ')).toBe(false);
    expect(temCampo(null)).toBe(false);
    expect(temCampo(undefined)).toBe(false);
  });

  it('autorizar na janela embutida só com external, desafio vivo e sem espera', () => {
    expect(podeAutorizarEmbutido('external', desafio(), false, false)).toBe(true);
    expect(podeAutorizarEmbutido('device', desafio(), false, false)).toBe(false);
    expect(podeAutorizarEmbutido('external', null, false, false)).toBe(false);
    expect(podeAutorizarEmbutido('external', desafio({ loginId: '  ' }), false, false)).toBe(false);
    expect(podeAutorizarEmbutido('external', desafio({ verificationUri: '' }), false, false)).toBe(
      false,
    );
    expect(podeAutorizarEmbutido('external', desafio(), true, false)).toBe(false);
    expect(podeAutorizarEmbutido('external', desafio(), false, true)).toBe(false);
  });
});

describe('mensagem de erro', () => {
  it('traduz invalid_request sem ecoar o código cru', () => {
    const texto = mensagemDeErro({ code: 'invalid_request', message: 'x', retryable: false });

    expect(texto).toContain('Confira');
    expect(texto).not.toContain('invalid_request');
  });

  it('distingue indisponível, timeout e falha interna', () => {
    expect(mensagemDeErro({ code: 'unsupported_capability' })).toContain('não está disponível');
    expect(mensagemDeErro({ code: 'engine_timeout' })).toContain('não respondeu');
    expect(mensagemDeErro({ code: 'internal' })).toContain('Tente novamente');
  });

  it('explica a janela embutida fechada e a janela que não abriu', () => {
    expect(mensagemDeErro({ code: 'auth_cancelled' })).toContain('fechada');
    expect(mensagemDeErro({ code: 'window_unavailable' })).toContain('janela');
  });

  it('nunca exibe a mensagem crua do shell', () => {
    const texto = mensagemDeErro({ code: 'internal', message: 'callback com code secreto' });

    expect(texto).not.toContain('secreto');
  });

  it('cai em mensagem genérica para valor desconhecido', () => {
    expect(mensagemDeErro(null)).toContain('Tente novamente');
    expect(mensagemDeErro(new Error('rede'))).toContain('Tente novamente');
  });
});
