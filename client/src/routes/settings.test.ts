import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it, vi } from 'vitest';

vi.mock('../lib/tocador/Tocador.svelte', () => ({
  getTocador: () => ({
    qualidadePedida: 'LOSSLESS',
    qualidadeRotulo: '16-BIT 44.1KHZ',
    erroQualidade: null,
    definirQualidade: () => Promise.resolve(true),
  }),
  setTocador: () => {},
}));

import Settings, { ITENS_CONFIGURACAO, secaoDaRota } from './Settings.svelte';

const fonte = readFileSync(new URL('./Settings.svelte', import.meta.url), 'utf8');

describe('tela de configurações', () => {
  it('mantém a identidade estável das seções do contrato', () => {
    const { body } = render(Settings);

    expect(body).toContain('id="conta"');
    expect(body).toContain('id="audio.qualidade"');
    expect(body).toContain('id="audio.saida"');
    expect(body).toContain('id="capas"');
    expect(body).toContain('id="capas.qualidade"');
    expect(body).toContain('id="capas.animadas"');
    expect(body).toContain('id="sobre"');
    expect(body).toContain('id="sobre.versao"');
  });

  it('oferece a busca e a navegação lateral por seção', () => {
    const { body } = render(Settings);

    expect(body).toContain('role="search"');
    expect(body).toContain('aria-label="Seções de configurações"');
    expect(body).toContain('href="#/settings/conta"');
    expect(body).toContain('href="#/settings/audio"');
    expect(body).toContain('href="#/settings/capas"');
    expect(body).toContain('href="#/settings/sobre"');
  });

  it('filtra por id, título e descrição com busca normalizada', () => {
    expect(fonte).toContain('idsVisiveis(ITENS_CONFIGURACAO, termo)');
    expect(fonte).toContain('secaoTemItemVisivel(secao.itens, visiveis)');
    expect(fonte).toContain('Nenhuma configuração encontrada');
    expect(fonte).toContain('bind:valor={termo}');
  });

  it('mostra a saída de áudio com dispositivo e modo exclusivo', () => {
    const { body } = render(Settings);

    expect(body).toContain('Saída de áudio');
    expect(body).toContain('Dispositivo');
    expect(body).toContain('Modo exclusivo');
    expect(body).toContain('Recarregar');
  });

  it('a saída lê devices, device.select, exclusive.set e o status do core', () => {
    expect(fonte).toContain('saidaAudio.carregarDispositivos()');
    expect(fonte).toContain('saidaAudio.selecionar(id)');
    expect(fonte).toContain('saidaAudio.definirExclusivo(ligado)');
    expect(fonte).toContain('textoFallbackSaida(saidaAudio.fallback)');
    expect(fonte).toContain('motivoVolumeBloqueado(true, saidaAudio.volumeTravado, saidaAudio.volumeLockReason)');
  });

  it('não mostra seção de reprodução, aparência ou efeitos sem contrato', () => {
    const { body } = render(Settings);

    expect(body).not.toContain('Exibir');
    expect(body).not.toContain('Modo do tocador');
    expect(body).not.toContain('Efeitos de transparência');
    expect(body).not.toContain('Pill flutuante');
    expect(body).not.toContain('Barra no rodapé');
  });

  it('não mostra o bloco de armazenamento de capas antes da wire 1.19', () => {
    const { body } = render(Settings);

    expect(body).not.toContain('Armazenamento em disco das capas');
    expect(body).not.toContain('Limpar cache de capas');
    expect(body).not.toContain('Otimizado (1 GB)');
    expect(body).not.toContain('capas.armazenamento');
    expect(fonte).not.toContain('CacheCapas');
    expect(ITENS_CONFIGURACAO.map((item) => item.id)).not.toContain('capas.armazenamento');
  });

  it('mantém o interruptor real de capas animadas ligado a cover.animated', () => {
    const { body } = render(Settings);

    expect(body).toContain('Capas animadas');
    expect(body).toContain('role="switch"');
    expect(body).toContain('Mostrar clipes');
    expect(fonte).toContain('preferenciasDeCapa.definirAnimadas(ligada)');
    expect(fonte).toContain('preferenciasDeCapa.definirQualidade(valor as CoverQualityId)');
  });

  it('sem resposta do core as preferências de capa ficam desabilitadas', () => {
    const { body } = render(Settings);

    expect(body).toMatch(/role="switch"[^>]*disabled/);
  });

  it('oferece a qualidade de reprodução com os tiers do wire', () => {
    const { body } = render(Settings);

    expect(body).toContain('Qualidade de reprodução');
    expect(body).toContain('role="radiogroup"');
    expect((body.match(/role="radio"/g) ?? []).length).toBe(4);
    expect(body).toContain('16-BIT 44.1KHZ');
  });

  it('a conta sem sessão convida a entrar pelo fluxo real', () => {
    const { body } = render(Settings);

    expect(body).toContain('Nenhuma conta conectada neste aparelho.');
    expect(body).toContain('href="#/auth"');
    expect(body).toContain('Entrar com TIDAL');
  });

  it('a saída da conta passa pelo comando real e confirma num diálogo', () => {
    expect(fonte).toContain("import { authLogout, authStatus, clientInfo } from '../lib/ipc/commands'");
    expect(fonte).toContain('await authLogout()');
    expect(fonte).toContain('<DangerAction');
    expect(fonte).toContain('titulo="Sair da conta?"');
  });

  it('lê a versão e as qualidades de client_info', () => {
    expect(fonte).toContain('await clientInfo()');
    expect(fonte).toContain('opcoesDeQualidade(info?.qualities)');
    expect(fonte).toContain('info.version');
  });

  it('mapeia o deep link para a seção de topo', () => {
    expect(secaoDaRota('conta')).toBe('conta');
    expect(secaoDaRota('audio')).toBe('audio');
    expect(secaoDaRota('audio.qualidade')).toBe('audio');
    expect(secaoDaRota('capas.animadas')).toBe('capas');
    expect(secaoDaRota('sobre.versao')).toBe('sobre');
    expect(secaoDaRota('desconhecida')).toBeNull();
    expect(secaoDaRota('')).toBeNull();
  });

  it('rola até a âncora do deep link', () => {
    expect(fonte).toContain('document.getElementById(alvo)?.scrollIntoView');
    expect(fonte).toContain("block: 'start'");
  });

  it('não injeta HTML cru', () => {
    expect(fonte).not.toContain('{@html}');
  });
});
