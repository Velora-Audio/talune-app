import { readFileSync } from 'node:fs';
import { afterEach, describe, expect, it } from 'vitest';
import { render } from 'svelte/server';
import CabecalhoAlbum, { formatarAno, formatarDuracaoCabecalho, formatarDuracaoTotal } from './CabecalhoAlbum.svelte';
import { preferenciasDeCapa } from '../../lib/ipc/preferenciasDeCapa.svelte';

const fonte = readFileSync(new URL('./CabecalhoAlbum.svelte', import.meta.url), 'utf8');

describe('CabecalhoAlbum helpers', () => {
  it('formata ano a partir de data ISO ou string', () => {
    expect(formatarAno('2026-03-15')).toBe('2026');
    expect(formatarAno('2024')).toBe('2024');
    expect(formatarAno(null)).toBeNull();
    expect(formatarAno('')).toBeNull();
  });

  it('formata duração total em minutos ou horas', () => {
    expect(formatarDuracaoTotal(180000)).toBe('3 min');
    expect(formatarDuracaoTotal(3660000)).toBe('1 h 1 min');
    expect(formatarDuracaoTotal(0)).toBeNull();
    expect(formatarDuracaoTotal(null)).toBeNull();
  });
});

describe('formatarDuracaoCabecalho', () => {
  it('usa min sem espaço e h com minutos', () => {
    expect(formatarDuracaoCabecalho(56 * 60_000)).toBe('56min');
    expect(formatarDuracaoCabecalho(72 * 60_000)).toBe('1h 12min');
    expect(formatarDuracaoCabecalho(0)).toBeNull();
    expect(formatarDuracaoCabecalho(null)).toBeNull();
  });
});

describe('CabecalhoAlbum render', () => {
  const base = { titulo: 'Album', artista: 'Artista', aoReproduzir: () => undefined };

  it('mostra ano, faixas e duração separados por ponto', () => {
    const { body } = render(CabecalhoAlbum, {
      props: { ...base, releaseDate: '1976-05-01', itemCount: 9, durationMs: 56 * 60_000 },
    });

    expect(body).toContain('1976');
    expect(body).toContain('9 faixas');
    expect(body).toContain('56min');
  });

  it('mostra o ícone Master só para hi_res e hi_res_192, com a cor do tier', () => {
    const max = render(CabecalhoAlbum, { props: { ...base, qualityTier: 'hi_res' } }).body;
    const maxCheio = render(CabecalhoAlbum, { props: { ...base, qualityTier: 'hi_res_192' } }).body;

    expect(max).toContain('aria-label="Master"');
    expect(max).toContain('data-tier="hi_res"');
    expect(maxCheio).toContain('data-tier="hi_res_192"');
    for (const qualityTier of ['lossless', 'lossy', null]) {
      const { body } = render(CabecalhoAlbum, { props: { ...base, qualityTier } });
      expect(body).not.toContain('Master');
      expect(body).not.toContain('MAX');
    }
  });

describe('CabecalhoAlbum explícito e play', () => {
  const base = { titulo: 'Album', artista: 'Artista', aoReproduzir: () => undefined };

  it('mostra [M] e [E] juntos na linha de detalhes', () => {
    const { body } = render(CabecalhoAlbum, {
      props: { ...base, qualityTier: 'hi_res', explicito: true, releaseDate: '2026-01-01', itemCount: 22 },
    });

    expect(body.indexOf('Master')).toBeGreaterThan(body.indexOf('22 faixas'));
    expect(body.indexOf('Conteúdo explícito')).toBeGreaterThan(body.indexOf('Master'));
  });

  it('o play volta sobre a capa do álbum', () => {
    const { body } = render(CabecalhoAlbum, { props: base });

    expect(body).toContain('tocar-capa');
    expect(body).toContain('Reproduzir Album');
  });
});
});

describe('CabecalhoAlbum capa animada', () => {
  const template = { url: 'https://images.example/{id}/{size}x{size}.jpg', sizes: [80, 640] };
  const base = {
    titulo: 'Album',
    artista: 'Artista',
    imagemId: 'alb/1',
    images: template,
    aoReproduzir: () => undefined,
  };

  afterEach(() => {
    preferenciasDeCapa.animadas = null;
    preferenciasDeCapa.movimentoLivre = false;
  });

  function liberar(): void {
    preferenciasDeCapa.animadas = true;
    preferenciasDeCapa.movimentoLivre = true;
  }

  it('monta o vídeo mudo em loop sobre a capa estática quando tudo permite', () => {
    liberar();

    const { body } = render(CabecalhoAlbum, { props: { ...base, videoCoverId: 'vid/1' } });

    expect(body).toContain('<img');
    expect(body).toContain('src="talune-cover://localhost/image%2F640%2Falb%2F1"');
    expect(body).toContain('<video');
    expect(body).toContain('src="talune-cover://localhost/video%2Fvid%2F1"');
    expect(body).toContain('poster="talune-cover://localhost/image%2F640%2Falb%2F1"');
    expect(body).toContain('preload="metadata"');
    for (const atributo of ['autoplay', 'muted', 'loop', 'playsinline']) {
      expect(body).toMatch(new RegExp(`<video[^>]*\\b${atributo}\\b`));
    }
    expect(body).toMatch(/<video[^>]*aria-hidden="true"/);
    expect(body).not.toContain('tidal');
  });

  it('não monta o vídeo com o interruptor desligado ou desconhecido', () => {
    preferenciasDeCapa.movimentoLivre = true;

    preferenciasDeCapa.animadas = false;
    expect(render(CabecalhoAlbum, { props: { ...base, videoCoverId: 'vid/1' } }).body).not.toContain('<video');

    preferenciasDeCapa.animadas = null;
    expect(render(CabecalhoAlbum, { props: { ...base, videoCoverId: 'vid/1' } }).body).not.toContain('<video');
  });

  it('não monta o vídeo com movimento reduzido pedido pelo sistema', () => {
    preferenciasDeCapa.animadas = true;
    preferenciasDeCapa.movimentoLivre = false;

    const { body } = render(CabecalhoAlbum, { props: { ...base, videoCoverId: 'vid/1' } });

    expect(body).not.toContain('<video');
    expect(body).toContain('<img');
  });

  it('não monta o vídeo sem id ou com id que carrega URL', () => {
    liberar();

    for (const videoCoverId of [null, undefined, '', '   ', 'https://resources.tidal.com/videos/a/640x640.mp4']) {
      const { body } = render(CabecalhoAlbum, { props: { ...base, videoCoverId } });
      expect(body).not.toContain('<video');
    }
  });

  it('tripwire: pausa fora da tela, solta o decodificador e volta à estática no erro', () => {
    expect(fonte).toContain('{@attach controlarClipe}');
    expect(fonte).toContain('onerror={() => (clipeFalhouEm = clipeUrl)}');
    expect(fonte).toContain('{@attach falhaDeCapa(capaUrl)}');
    expect(fonte).toContain('preload="metadata"');
    expect(fonte).toContain('prefers-reduced-motion: no-preference');
    expect(fonte).not.toContain('prefers-reduced-motion: reduce');
  });

  it('favoritar reflete salvo, pendente e motivo', () => {
    const base = { titulo: 'Playlist', artista: 'Dona', aoReproduzir: () => undefined };
    const salva = render(CabecalhoAlbum, {
      props: { ...base, aoFavoritar: () => undefined, favoritado: true },
    }).body;

    expect(salva).toContain('aria-pressed="true"');
    expect(salva).toContain('Remover dos favoritos');

    const pendente = render(CabecalhoAlbum, {
      props: { ...base, aoFavoritar: () => undefined, favoritarDesabilitado: true },
    }).body;

    expect(pendente).toContain('disabled');

    const motivo = render(CabecalhoAlbum, {
      props: { ...base, aoFavoritar: () => undefined, favoritarMotivo: 'Nada' },
    }).body;

    expect(motivo).toContain('title="Nada"');
  });
});
describe('CabecalhoAlbum dono da playlist', () => {
  const base = { titulo: 'Playlist', artista: 'Dona', aoReproduzir: () => undefined };

  it('mostra o dono que o wire manda', () => {
    const { body } = render(CabecalhoAlbum, { props: base });

    expect(body).toMatch(/class="artista-nome[^"]*">Dona<\/span>/);
  });

  it('nao monta a linha de artista quando o wire nao manda dono', () => {
    const { body } = render(CabecalhoAlbum, { props: { ...base, artista: '' } });

    expect(body).not.toContain('linha-artista');
    expect(body).not.toContain('artista-nome');
  });
});
