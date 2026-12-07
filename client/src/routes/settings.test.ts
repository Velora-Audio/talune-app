import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { afterEach, describe, expect, it, vi } from 'vitest';

vi.mock('../lib/tocador/Tocador.svelte', () => ({
  getTocador: () => ({
    faixaId: '',
    tocando: false,
    foto: null,
    qualidadePedida: 'LOSSLESS',
    qualidadeRotulo: '16-BIT 44.1KHZ',
    erroQualidade: null,
    definirQualidade: () => Promise.resolve(true),
  }),
  setTocador: () => {},
}));

import { idsVisiveis } from '../lib/configuracoes/busca';
import { termoBuscaConfiguracoes } from '../lib/configuracoes/buscaTermo.svelte';
import { efeitos } from '../lib/janela/efeitos.svelte';
import { plataforma } from '../lib/janela/plataforma.svelte';
import { modoTocador } from '../lib/ipc/modoTocador.svelte';
import { scrobble } from '../lib/ipc/scrobble.svelte';
import { accentDoSistema, seloDeQualidade } from '../lib/configuracoes/preferenciaLocal.svelte';
import { filtrarExplicito } from '../lib/configuracoes/explicito.svelte';
import { en, es, ptBR } from '../lib/i18n/index';
import Settings, { SECOES_CONFIGURACAO, itensConfiguracao, secaoDaRota } from './Settings.svelte';

const fonte = readFileSync(new URL('./Settings.svelte', import.meta.url), 'utf8');
const itens = itensConfiguracao(ptBR, 'pt-BR');

function itemDoIndice(body: string, secao: string): string {
  const inicio = body.indexOf(`data-secao="${secao}"`);
  if (inicio < 0) return '';
  const proximo = body.indexOf('data-secao=', inicio + 1);
  return body.slice(inicio, proximo < 0 ? undefined : proximo);
}

afterEach(() => {
  efeitos.definir(true);
  modoTocador.definir('compacta');
  plataforma.material = null;
  accentDoSistema.definir(true);
  seloDeQualidade.definir(true);
  filtrarExplicito.definir(false);
  scrobble.disponivel = true;
  termoBuscaConfiguracoes.valor = '';
});

describe('tela de configurações', () => {
  it('sair derruba a sessão global junto com o estado local', () => {
    expect(fonte).toContain('sessaoAuth.encerrar()');
  });
  it('oferece os interruptores de accent do sistema e de selo de qualidade', () => {
    const { body } = render(Settings);

    expect(body).toContain('id="aparencia.accent"');
    expect(body).toContain('id="aparencia.selo"');
    expect(body).toContain('Accent do sistema');
    expect(body).toContain('Selo de qualidade');
    expect(body).toContain('Desligado mantém sempre o teal do Talune.');
    expect(body).toContain('Desligado esconde o selo.');
  });

  it('mostra o título no topo com a busca na mesma linha', () => {
    const { body } = render(Settings);

    expect(body).toContain('data-focus-key="route-settings"');
    expect(body).toContain('>Configurações</h1>');
    expect(body.match(/<h1/g)).toHaveLength(1);
    expect(body.indexOf('settings-title')).toBeLessThan(body.indexOf('role="search"'));
    expect(body).not.toContain('class="tl-visualmente-oculto" data-focus-key="route-settings"');
  });

  it('os dois interruptores nascem ligados e refletem a preferência', () => {
    const ligados = render(Settings).body.match(/aria-checked="true"/g)?.length ?? 0;

    accentDoSistema.definir(false);
    seloDeQualidade.definir(false);
    const desligados = render(Settings).body.match(/aria-checked="true"/g)?.length ?? 0;

    expect(ligados - desligados).toBe(2);
  });

  it('liga os interruptores às preferências locais', () => {
    expect(fonte).toContain('marcado={accentDoSistema.ligado}');
    expect(fonte).toContain('marcado={seloDeQualidade.ligado}');
    expect(fonte).toContain('definirAccentDoSistema(ligado)');
    expect(fonte).toContain('definirSeloDeQualidade(visivel)');
  });

  it('a busca encontra accent e selo', () => {
    expect(idsVisiveis(itens, 'accent').has('aparencia.accent')).toBe(true);
    expect(idsVisiveis(itens, 'destaque').has('aparencia.accent')).toBe(true);
    expect(idsVisiveis(itens, 'selo').has('aparencia.selo')).toBe(true);
    expect(idsVisiveis(itens, 'tier').has('aparencia.selo')).toBe(true);
  });

  it('mantém a identidade estável das seções do contrato', () => {
    const { body } = render(Settings);

    expect(body).toContain('id="conta"');
    expect(body).toContain('id="audio.qualidade"');
    expect(body).toContain('id="audio.saida"');
    expect(body).not.toContain('id="capas"');
    expect(body).toContain('id="capas.animadas"');
    expect(body).toContain('id="aparencia"');
    expect(body).toContain('id="aparencia.transparencia"');
    expect(body).toContain('id="aparencia.tocador"');
    expect(body).toContain('id="sobre"');
    expect(body).toContain('id="sobre.versao"');
    expect(body).toContain('id="sobre.cache"');
    expect(body).toContain('id="sobre.atualizacao"');
  });

  it('oferece a busca e a navegação lateral por seção', () => {
    const { body } = render(Settings);

    expect(body).toContain('role="search"');
    expect(body).toContain('aria-label="Seções de configurações"');
    expect(body).toContain('href="#/settings/conta"');
    expect(body).toContain('href="#/settings/audio"');
    expect(body).toContain('href="#/settings/aparencia"');
    expect(body).toContain('href="#/settings/idioma"');
    expect(body).toContain('href="#/settings/janela"');
    expect(body).toContain('href="#/settings/integracoes"');
    expect(body).toContain('href="#/settings/sobre"');
    expect(body).not.toContain('href="#/settings/capas"');
  });

  it('agrupa as seções na ordem conta, áudio, aparência, idioma, janela, integrações e sobre', () => {
    expect(SECOES_CONFIGURACAO.map((secao) => secao.id)).toEqual([
      'conta',
      'audio',
      'aparencia',
      'idioma',
      'janela',
      'integracoes',
      'sobre',
    ]);
  });

  it('cada item do catálogo pertence a exatamente uma seção e renderiza com o id', () => {
    const { body } = render(Settings);
    const itensDasSecoes = SECOES_CONFIGURACAO.flatMap((secao) => [...secao.itens]);
    const ids = itens.map((item) => item.id);

    expect([...itensDasSecoes].sort()).toEqual([...ids].sort());
    expect(new Set(itensDasSecoes).size).toBe(itensDasSecoes.length);
    for (const id of ids) expect(body).toContain(`id="${id}"`);
  });

  it('o filtro de explicit é uma linha própria da seção de áudio e persiste', () => {
    const { body } = render(Settings);
    const audio = SECOES_CONFIGURACAO.find((secao) => secao.id === 'audio');

    expect(audio?.itens).toContain('audio.explicito');
    expect(body).toContain('id="audio.explicito"');
    expect(body).toContain('Ocultar faixas explícitas');
    expect(body.indexOf('id="audio.exclusivo"')).toBeLessThan(body.indexOf('id="audio.explicito"'));
    expect(idsVisiveis(itens, 'explicito').has('audio.explicito')).toBe(true);
    expect(idsVisiveis(itens, 'ocultar').has('audio.explicito')).toBe(true);
    expect(fonte).toContain('marcado={filtrarExplicito.ligado}');
    expect(fonte).toContain('filtrarExplicito.definir(ligado)');
    expect(fonte).toContain('explicitAllowSet(!ligado)');

    const gravados = new Map<string, string>();
    vi.stubGlobal('localStorage', {
      getItem: (chave: string) => gravados.get(chave) ?? null,
      setItem: (chave: string, valor: string) => {
        gravados.set(chave, valor);
      },
    });

    filtrarExplicito.definir(true);

    expect(gravados.get('talune.filtrar-explicito')).toBe('ligado');
    expect(filtrarExplicito.ligado).toBe(true);

    filtrarExplicito.definir(false);

    expect(gravados.get('talune.filtrar-explicito')).toBe('desligado');
    vi.unstubAllGlobals();
  });

  it('o modo exclusivo é uma linha própria da seção de áudio', () => {
    const { body } = render(Settings);
    const audio = SECOES_CONFIGURACAO.find((secao) => secao.id === 'audio');

    expect(audio?.itens).toEqual(['audio.qualidade', 'audio.saida', 'audio.exclusivo', 'audio.explicito']);
    expect(body).toContain('id="audio.exclusivo"');
    expect(body.indexOf('id="audio.saida"')).toBeLessThan(body.indexOf('id="audio.exclusivo"'));
    expect(idsVisiveis(itens, 'exclusivo').has('audio.exclusivo')).toBe(true);
    expect(idsVisiveis(itens, 'wasapi').has('audio.saida')).toBe(true);
  });

  it('capas animadas vivem na seção de aparência e o deep link antigo continua válido', () => {
    const aparencia = SECOES_CONFIGURACAO.find((secao) => secao.id === 'aparencia');

    expect(aparencia?.itens).toContain('capas.animadas');
    expect(secaoDaRota('capas')).toBe('aparencia');
    expect(secaoDaRota('capas.animadas')).toBe('aparencia');
  });

  it('filtra por id, título e descrição com busca normalizada', () => {
    expect(fonte).toContain('idsVisiveis(itens, termoBuscaConfiguracoes.valor)');
    expect(fonte).toContain("secaoTemItemVisivel(itensDaSecao('conta'), visiveis)");
    expect(fonte).toContain('ajustes.vazio.titulo');
    expect(fonte).toContain('bind:valor={termoBuscaConfiguracoes.valor}');
  });

  it('indexa a busca nos textos do idioma ativo', () => {
    const emIngles = itensConfiguracao(en, 'en');

    expect(idsVisiveis(emIngles, 'window').has('janela.fechar')).toBe(true);
    expect(idsVisiveis(emIngles, 'update').has('sobre.atualizacao')).toBe(true);
    expect(idsVisiveis(emIngles, 'account').has('conta')).toBe(true);
    expect(idsVisiveis(emIngles, 'audio output').has('audio.saida')).toBe(true);
    expect(idsVisiveis(emIngles, 'quality').has('audio.qualidade')).toBe(true);

    const emEspanhol = itensConfiguracao(es, 'es');

    expect(idsVisiveis(emEspanhol, 'ventana').has('janela.fechar')).toBe(true);
    expect(idsVisiveis(emEspanhol, 'actualización').has('sobre.atualizacao')).toBe(true);
    expect(idsVisiveis(emEspanhol, 'cuenta').has('conta')).toBe(true);
    expect(idsVisiveis(emEspanhol, 'calidad').has('audio.qualidade')).toBe(true);
  });

  it('não casa o texto de outro idioma no índice em pt-BR', () => {
    expect(idsVisiveis(itens, 'account').has('conta')).toBe(false);
    expect(idsVisiveis(itens, 'cuenta').has('conta')).toBe(false);
  });

  it('a busca ignora separadores entre as palavras', () => {
    expect(idsVisiveis(itens, 'bit perfect').has('audio.exclusivo')).toBe(true);
    expect(idsVisiveis(itens, 'bit-perfect').has('audio.exclusivo')).toBe(true);
    expect(idsVisiveis(itens, 'last fm').has('scrobble.lastfm')).toBe(true);
    expect(idsVisiveis(itens, 'last.fm').has('scrobble.lastfm')).toBe(true);
  });

  it('mantém o termo da busca ao trocar de seção ou entrar por deep link', () => {
    termoBuscaConfiguracoes.valor = 'audio';

    const naAudio = render(Settings, { props: { params: { secao: 'audio' } } }).body;
    const noSobre = render(Settings, { props: { params: { secao: 'sobre' } } }).body;

    expect(naAudio).toContain('value="audio"');
    expect(noSobre).toContain('value="audio"');
    expect(termoBuscaConfiguracoes.valor).toBe('audio');
  });

  it('não rola para seção sem item visível enquanto a busca filtra', () => {
    expect(fonte).toContain('if (buscaAtiva && !secaoTemItemVisivel(itensDaSecao(alvo), visiveis)) return;');
  });

  it('o clique no índice não rola antes da rota', () => {
    expect(fonte).not.toContain('document.getElementById(secao.id)?.scrollIntoView');
  });

  it('mantém as seções no índice com contagem e desabilita as vazias', () => {
    termoBuscaConfiguracoes.valor = 'bit perfect';
    const { body } = render(Settings);

    expect(itemDoIndice(body, 'audio')).not.toContain('aria-disabled');
    expect(itemDoIndice(body, 'conta')).toContain('aria-disabled="true"');
    expect(itemDoIndice(body, 'audio')).toContain('>1<');
    expect(itemDoIndice(body, 'conta')).toContain('>0<');
    expect(itemDoIndice(body, 'conta')).not.toContain('href=');
    expect(itemDoIndice(body, 'audio')).toContain('href="#/settings/audio"');
  });

  it('anuncia o total de resultados da busca', () => {
    termoBuscaConfiguracoes.valor = 'bit perfect';
    const { body } = render(Settings);

    expect(body).toContain('aria-live="polite"');
    expect(body).toContain('1 resultado');
  });

  it('a linha da versão entra no filtro como as demais', () => {
    termoBuscaConfiguracoes.valor = 'versao';
    const comVersao = render(Settings).body;

    expect(comVersao).toContain('id="sobre.versao"');
    expect(comVersao).not.toContain('id="aparencia.transparencia"');

    termoBuscaConfiguracoes.valor = 'transparencia';
    const comTransparencia = render(Settings).body;

    expect(comTransparencia).toContain('id="aparencia.transparencia"');
    expect(comTransparencia).not.toContain('id="sobre.versao"');
    expect(fonte).toContain("visivel('sobre.versao')");
  });

  it('mostra o Last.fm indisponível em vez de sumir com a seção', () => {
    scrobble.disponivel = false;
    const { body } = render(Settings);

    expect(body).toContain('id="integracoes"');
    expect(body).toContain('id="scrobble.lastfm"');
    expect(body).toContain('Indisponível no contrato atual.');
    expect(fonte).not.toContain('{#if scrobble.disponivel &&');
    expect(idsVisiveis(itens, 'lastfm').has('scrobble.lastfm')).toBe(true);
    expect(idsVisiveis(itens, 'indisponivel').has('scrobble.lastfm')).toBe(true);
  });

  it('a mensagem de vazio repete o termo digitado', () => {
    termoBuscaConfiguracoes.valor = 'zzz';

    const { body } = render(Settings);

    expect(body).toContain('Nenhum item casa com “zzz”');
    expect(fonte).toContain('termo={termoBuscaConfiguracoes.valor}');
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
    expect(fonte).toContain('marcado={saidaAudio.exclusivo}');
    expect(fonte).toContain('textoFallbackSaida(saidaAudio.fallback)');
    expect(fonte).toContain('motivoVolumeBloqueado(true, saidaAudio.volumeTravado, saidaAudio.volumeLockReason)');
  });

  it('mostra a aparência com transparência e modo do tocador', () => {
    const { body } = render(Settings);

    expect(body).toContain('Efeitos de transparência');
    expect(body).toContain('Mica no Windows, Liquid Glass no Apple');
    expect(body).toContain('Desligado deixa o fundo sólido.');
    expect(body).toContain('Pill flutuante');
    expect(body).toContain('Barra no rodapé');
    expect(body).toContain('role="switch"');
    expect(body).toContain('role="radiogroup"');
  });

  it('liga a transparência ao estado real e ao material da plataforma', () => {
    expect(fonte).toContain('marcado={efeitos.ligado}');
    expect(fonte).toContain('aoAlternar={alternarTransparencia}');
    expect(fonte).toContain('definirTransparencia(ligada)');
    expect(fonte).toContain('plataforma.material');
  });

  it('sem material do sistema a nota aparece e o interruptor continua ativo', () => {
    const semMaterial = render(Settings).body;

    expect(semMaterial).toContain('Este sistema não oferece material de janela; o fundo fica sólido.');

    plataforma.material = 'mica';
    const comMaterial = render(Settings).body;

    expect(comMaterial).not.toContain('Este sistema não oferece material de janela');
  });

  it('liga o modo do tocador ao segmentado com as duas variantes', () => {
    expect(fonte).toContain('VARIANTES_TOCADOR.map');
    expect(fonte).toContain('valor={modoTocador.variante}');
    expect(fonte).toContain('aoEscolher={escolherModoTocador}');
    expect(fonte).toContain('definirModoTocador(valor)');
  });

  it('a busca encontra transparência e tocador', () => {
    const transparencia = idsVisiveis(itens, 'transparência');
    const tocador = idsVisiveis(itens, 'tocador');

    expect(transparencia.has('aparencia.transparencia')).toBe(true);
    expect(tocador.has('aparencia.tocador')).toBe(true);
  });

  it('não mostra o bloco de armazenamento de capas antes da wire 1.19', () => {
    const { body } = render(Settings);

    expect(body).not.toContain('Armazenamento em disco das capas');
    expect(body).not.toContain('Limpar cache de capas');
    expect(body).not.toContain('Otimizado (1 GB)');
    expect(body).not.toContain('capas.armazenamento');
    expect(fonte).not.toContain('CacheCapas');
    expect(itens.map((item) => item.id)).not.toContain('capas.armazenamento');
  });

  it('mantém só o interruptor real de capas animadas ligado a cover.animated', () => {
    const { body } = render(Settings);

    expect(body).toContain('Capas animadas');
    expect(body).toContain('role="switch"');
    expect(body).toContain('Mostrar clipes');
    expect(fonte).toContain('preferenciasDeCapa.definirAnimadas(ligada)');
    expect(fonte).toContain('erro={preferenciasDeCapa.erro}');
    expect(body).not.toContain('Qualidade das capas');
    expect(body).not.toContain('capas.qualidade');
    expect(fonte).not.toContain('preferenciasDeCapa.definirQualidade');
    expect(itens.map((item) => item.id)).not.toContain('capas.qualidade');
  });

  it('sem resposta do core as preferências de capa ficam desabilitadas', () => {
    const { body } = render(Settings);

    expect(body).toMatch(/role="switch"[^>]*disabled/);
  });

  it('oferece a qualidade de reprodução com os tiers do wire', () => {
    const { body } = render(Settings);
    const qualidade = body.slice(body.indexOf('id="audio.qualidade"'), body.indexOf('id="audio.saida"'));

    expect(body).toContain('Qualidade de reprodução');
    expect(body).toContain('role="radiogroup"');
    expect((qualidade.match(/role="radio"/g) ?? []).length).toBe(4);
    expect(body).toContain('16-BIT 44.1KHZ');
  });

  it('a conta sem sessão convida a entrar pelo fluxo real', () => {
    const { body } = render(Settings);

    expect(body).toContain('Nenhuma conta conectada neste aparelho.');
    expect(body).toContain('href="#/auth"');
    expect(body).toContain('Entrar com TIDAL');
  });

  it('a seção de janela guarda a preferência local de continuar tocando', () => {
    const { body } = render(Settings);

    expect(body).toContain('id="janela"');
    expect(body).toContain('id="janela.fechar"');
    expect(body).toContain('Fechar continua tocando');
    expect(idsVisiveis(itens, 'segundo plano').has('janela.fechar')).toBe(true);
    expect(idsVisiveis(itens, 'background').has('janela.fechar')).toBe(true);
  });

  it('o interruptor da janela liga a preferência local ao shell', () => {
    expect(fonte).toContain("from '../lib/configuracoes/fecharContinuaTocando.svelte'");
    expect(fonte).toContain('marcado={fecharContinuaTocando.ligado}');
    expect(fonte).toContain('aoAlternar={alternarFecharContinua}');
    expect(fonte).toContain('fecharContinuaTocando.definir(ligada)');
    expect(fonte).toContain('fecharContinuaTocando.sincronizar()');
  });

  it('o scrobble ao vivo refresca o status na troca de faixa e mostra o ouvido agora', () => {
    expect(fonte).toContain("if (tocador.faixaId === '') return;");
    expect(fonte).toContain('void scrobble.atualizarStatus()');
    expect(fonte).toContain('ajustes.scrobble.ouvindo.titulo');
    expect(fonte).toContain("scrobble.conectado && tocador.faixaId !== ''");
  });

  it('o Last.fm vive na seção de integrações, sem roubar o entrar da conta', () => {
    const { body } = render(Settings);

    expect(body).toContain('id="scrobble.lastfm"');
    expect(body).toContain('id="integracoes"');
    expect(body).toContain('Last.fm');
    expect(body).toContain('Nenhuma conta do Last.fm conectada.');
    expect(body).toContain('Conectar Last.fm');
    expect(fonte).toContain('scrobble.definirHabilitado(ligada)');
    expect(fonte).toContain('scrobble.conectar()');
    expect(fonte).toContain('scrobble.desconectar()');
    expect(fonte).toContain('scrobble.carregar()');
    expect(fonte).not.toContain('verification_uri');
    expect(idsVisiveis(itens, 'last.fm').has('scrobble.lastfm')).toBe(true);
    expect(idsVisiveis(itens, 'scrobble').has('scrobble.lastfm')).toBe(true);
  });

  it('não conclui login por conta própria: entrar é só o link para /auth, que registra a entrada', () => {
    expect(fonte).not.toMatch(/authLogin|authComplete|authAutorizarEmbutido/);
    expect(fonte).not.toContain('concluirLogin');
    expect(fonte.match(/href="#\/auth"/g)).toHaveLength(1);
  });

  it('a saída da conta passa pelo comando real e confirma num diálogo', () => {
    expect(fonte).toContain("import { authLogout, authStatus, cacheTamanho, clientInfo, contaGet, explicitAllowSet } from '../lib/ipc/commands'");
    expect(fonte).toContain('await authLogout()');
    expect(fonte).toContain('<DangerAction');
    expect(fonte).toContain('ajustes.sair.titulo');
  });

  it('lê a versão e as qualidades de client_info', () => {
    expect(fonte).toContain('await clientInfo()');
    expect(fonte).toContain('opcoesDeQualidade(info?.qualities)');
    expect(fonte).toContain('info.version');
  });

  it('mostra o tamanho do cache medido pelo shell, sem apagar nada', () => {
    const { body } = render(Settings);

    expect(body).toContain('id="sobre.cache"');
    expect(body).toContain('Espaço ocupado pelos dados temporários do cliente');
    expect(fonte).toContain('await cacheTamanho()');
    expect(fonte).toContain('formatarBytes(cache.bytes');
    expect(fonte).toContain('ajustes.sobre.cache.arquivos');
    expect(fonte).not.toContain('remover');
  });

  it('o Sobre oferece a atualização conduzida pelo shell', () => {
    const { body } = render(Settings);

    expect(body).toContain('id="sobre.atualizacao"');
    expect(body).toContain('Nenhuma verificação em andamento.');
    expect(body).toContain('Procurar atualizações');
    expect(body).toContain('Atualizar automaticamente');
    expect(fonte).toContain('atualizador.verificar()');
    expect(fonte).toContain('atualizador.baixarInstalar()');
    expect(fonte).toContain('atualizador.instalarAgora()');
    expect(fonte).toContain('atualizador.reiniciarAgora()');
    expect(fonte).toContain('atualizador.adiar()');
    expect(fonte).toContain('atualizador.definirAutomatico(ligada)');
    expect(fonte).toContain('atualizador.carregar()');
    expect(fonte).toContain('ajustes.atualizacao.verificar');
    expect(fonte).toContain('ajustes.atualizacao.instalar');
    expect(fonte).toContain('ajustes.atualizacao.reiniciar');
    expect(fonte).toContain('ajustes.atualizacao.reiniciarTexto');
    expect(idsVisiveis(itens, 'atualizacao').has('sobre.atualizacao')).toBe(true);
    expect(idsVisiveis(itens, 'update').has('sobre.atualizacao')).toBe(true);
    expect(idsVisiveis(itens, 'reiniciar').has('sobre.atualizacao')).toBe(true);
  });

  it('mapeia o deep link para a seção de topo', () => {
    expect(secaoDaRota('conta')).toBe('conta');
    expect(secaoDaRota('audio')).toBe('audio');
    expect(secaoDaRota('audio.qualidade')).toBe('audio');
    expect(secaoDaRota('capas.animadas')).toBe('aparencia');
    expect(secaoDaRota('aparencia')).toBe('aparencia');
    expect(secaoDaRota('aparencia.tocador')).toBe('aparencia');
    expect(secaoDaRota('integracoes')).toBe('integracoes');
    expect(secaoDaRota('scrobble.lastfm')).toBe('integracoes');
    expect(secaoDaRota('janela')).toBe('janela');
    expect(secaoDaRota('janela.fechar')).toBe('janela');
    expect(secaoDaRota('sobre.versao')).toBe('sobre');
    expect(secaoDaRota('sobre.cache')).toBe('sobre');
    expect(secaoDaRota('sobre.atualizacao')).toBe('sobre');
    expect(secaoDaRota('desconhecida')).toBeNull();
    expect(secaoDaRota('')).toBeNull();
  });

  it('rola até a âncora do deep link', () => {
    expect(fonte).toContain('document.getElementById(alvo)');
    expect(fonte).toContain('destino?.scrollIntoView');
    expect(fonte).toContain("block: 'start'");
    expect(fonte).toContain('document.getElementById(secaoAtiva)');
  });

  it('não injeta HTML cru', () => {
    expect(fonte).not.toContain('{@html}');
  });

  it('o crossfade mora na linha de qualidade e trava no modo exclusivo', () => {
    const { body } = render(Settings);

    expect(fonte).toContain('CrossfadeControle');
    expect(fonte).toContain('desabilitado={saidaAudio.exclusivo ?? false}');
    expect(body).toContain('>Crossfade<');
    expect(body.indexOf('id="audio.qualidade"')).toBeLessThan(body.indexOf('>Crossfade<'));
    expect(body.indexOf('>Crossfade<')).toBeLessThan(body.indexOf('id="audio.saida"'));
    expect(idsVisiveis(itens, 'crossfade').has('audio.qualidade')).toBe(true);
  });

  it('o armazenamento esvazia e otimiza o cache com tamanho do shell', () => {
    const { body } = render(Settings);

    expect(body).toContain('id="sobre.armazenamento"');
    expect(body).toContain('Esvaziar cache');
    expect(body).toContain('Otimizar cache');
    expect(fonte).toContain('cacheLimpar()');
    expect(fonte).toContain('cachePodar()');
    expect(fonte).toContain('cache.esvaziado');
    expect(fonte).toContain('cache.otimizado');
    expect(fonte).toContain('cache.erro');
    expect(idsVisiveis(itens, 'armazenamento').has('sobre.armazenamento')).toBe(true);
    expect(idsVisiveis(itens, 'esvaziar').has('sobre.armazenamento')).toBe(true);
    expect(idsVisiveis(itens, 'otimizar').has('sobre.armazenamento')).toBe(true);
  });

  it('a janela oferece iniciar com o sistema e minimizado', () => {
    const { body } = render(Settings);

    expect(body).toContain('id="janela.autostart"');
    expect(body).toContain('id="janela.minimizado"');
    expect(body).toContain('Iniciar com o sistema');
    expect(body).toContain('Iniciar minimizado');
    expect(fonte).toContain('autostart.carregar()');
    expect(fonte).toContain('autostart.definir(ligado)');
    expect(fonte).toContain('marcado={autostart.ligado}');
    expect(fonte).toContain('marcado={fecharContinuaTocando.ligado}');
    expect(idsVisiveis(itens, 'autostart').has('janela.autostart')).toBe(true);
    expect(idsVisiveis(itens, 'minimizado').has('janela.minimizado')).toBe(true);
    expect(idsVisiveis(itens, 'iniciar com o sistema').has('janela.autostart')).toBe(true);
  });
});
