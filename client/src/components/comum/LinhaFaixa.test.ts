import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { render } from 'svelte/server';
import { afterEach, describe, expect, it } from 'vitest';
import LinhaFaixa, { formatarDuracao, formatarNumero } from './LinhaFaixa.svelte';
import { filtrarExplicito, ocultarExplicito } from '../../lib/configuracoes/explicito.svelte';

afterEach(() => {
  filtrarExplicito.definir(false);
});

const aqui = dirname(fileURLToPath(import.meta.url));

function fonte(): string {
  return readFileSync(join(aqui, 'LinhaFaixa.svelte'), 'utf8');
}

function temClasse(markup: string, nome: string): boolean {
  return [...markup.matchAll(/class="([^"]*)"/g)].some((achado) =>
    (achado[1] ?? '').split(' ').includes(nome),
  );
}

describe('formatarNumero', () => {
  it('preenche a posição com dois dígitos', () => {
    expect(formatarNumero(1)).toBe('01');
    expect(formatarNumero(10)).toBe('10');
    expect(formatarNumero(104)).toBe('104');
  });

  it('devolve nulo quando não há posição válida', () => {
    expect(formatarNumero(null)).toBeNull();
    expect(formatarNumero(undefined)).toBeNull();
    expect(formatarNumero(0)).toBeNull();
    expect(formatarNumero(-3)).toBeNull();
    expect(formatarNumero(Number.NaN)).toBeNull();
    expect(formatarNumero(Number.POSITIVE_INFINITY)).toBeNull();
  });
});

describe('formatarDuracao', () => {
  it('formata m:ss', () => {
    expect(formatarDuracao(252_000)).toBe('4:12');
    expect(formatarDuracao(5_000)).toBe('0:05');
    expect(formatarDuracao(59_600)).toBe('1:00');
    expect(formatarDuracao(3_723_000)).toBe('62:03');
  });

  it('devolve nulo quando não há duração válida', () => {
    expect(formatarDuracao(null)).toBeNull();
    expect(formatarDuracao(undefined)).toBeNull();
    expect(formatarDuracao(0)).toBeNull();
    expect(formatarDuracao(-2_000)).toBeNull();
    expect(formatarDuracao(Number.NaN)).toBeNull();
  });
});

describe('LinhaFaixa', () => {
  it('mostra número, título, artista e duração', () => {
    const { body } = render(LinhaFaixa, {
      props: {
        id: 'faixa-1',
        numero: 1,
        titulo: 'Fio de Luz',
        artista: 'Íris Cobalto',
        duracaoMs: 252_000,
        aoTocar: () => {},
      },
    });

    expect(temClasse(body, 'linha-faixa')).toBe(true);
    expect(temClasse(body, 'numero')).toBe(true);
    expect(temClasse(body, 'titulo')).toBe(true);
    expect(temClasse(body, 'artista')).toBe(true);
    expect(temClasse(body, 'duracao')).toBe(true);
    expect(body).toContain('>01<');
    expect(body).toContain('Fio de Luz');
    expect(body).toContain('Íris Cobalto');
    expect(body).toContain('4:12');
  });

  it('mostra o selo de explícito quando a faixa é explícita', () => {
    const { body } = render(LinhaFaixa, {
      props: { id: 'faixa-1', titulo: 'Fio de Luz', explicito: true, aoTocar: () => {} },
    });

    expect(body).toContain('selo-explicito');
    expect(body).toContain('aria-label="Conteúdo explícito"');
  });

  it('omite artista e duração ausentes, sem elemento sobrando', () => {
    const { body } = render(LinhaFaixa, {
      props: { id: 'faixa-1', titulo: 'Fio de Luz', aoTocar: () => {} },
    });

    expect(temClasse(body, 'artista')).toBe(false);
    expect(temClasse(body, 'duracao')).toBe(false);
    expect(temClasse(body, 'numero')).toBe(true);
    expect(body).not.toContain('0:00');
  });

  it('artista em branco também não vira elemento', () => {
    const { body } = render(LinhaFaixa, {
      props: { id: 'faixa-1', titulo: 'Fio de Luz', artista: '   ', aoTocar: () => {} },
    });

    expect(temClasse(body, 'artista')).toBe(false);
  });

  it('número ausente não vira zero nem texto inventado', () => {
    const { body } = render(LinhaFaixa, {
      props: { id: 'faixa-1', numero: null, titulo: 'Fio de Luz', aoTocar: () => {} },
    });

    expect(temClasse(body, 'numero')).toBe(true);
    expect(body).not.toContain('>00<');
    expect(body).not.toContain('>0<');
  });

  it('marca a faixa atual sem inventar estado quando não toca', () => {
    const props = {
      id: 'faixa-1',
      titulo: 'Fio de Luz',
      aoTocar: () => {},
    };

    const parada = render(LinhaFaixa, { props }).body;
    expect(parada).not.toContain('aria-current');
    expect(parada).not.toContain('data-tocando');

    const tocando = render(LinhaFaixa, { props: { ...props, tocando: true } }).body;
    expect(tocando).toContain('aria-current="true"');
    expect(tocando).toContain('data-tocando');
  });

  it('mostra coração preenchido em faixa curtida mesmo sem ação de favoritar', () => {
    const { body } = render(LinhaFaixa, {
      props: { id: 'faixa-1', titulo: 'Fio de Luz', favorita: true, aoTocar: () => {} },
    });

    expect(body).toContain('botao-favorito');
    expect(body).toContain('data-preenchido');
    expect(body).toContain('aria-label="Faixa curtida"');
    expect(body).toContain('disabled');
  });

  it('reticências só nascem com callback de menu', () => {
    const semCallback = render(LinhaFaixa, {
      props: { id: 'faixa-1', titulo: 'Fio de Luz', aoTocar: () => {} },
    }).body;

    expect(semCallback).not.toContain('Mais ações');
    expect(temClasse(semCallback, 'menu')).toBe(false);

    const comCallback = render(LinhaFaixa, {
      props: { id: 'faixa-1', titulo: 'Fio de Luz', aoTocar: () => {}, aoAbrirMenu: () => {} },
    }).body;

    expect(comCallback).toContain('Mais ações para Fio de Luz');
    expect(temClasse(comCallback, 'menu')).toBe(true);
  });

  it('tripwire: a linha toca pelo id e o menu recebe o id', () => {
    const origem = fonte();

    expect(origem).toContain('onclick={() => aoTocar(id)}');
    expect(origem).toContain('aoAbrirMenu?.(id, {');
    expect(origem).toContain("from '../Icone.svelte'");
    expect(origem).not.toContain('{@html}');
  });

  it('um clique seleciona e dois tocam quando há callback de seleção', () => {
    const origem = fonte();

    expect(origem).toContain('aoSelecionar');
    expect(origem).toContain('ondblclick');
    expect(origem).toContain('data-selecionada');

    const css = origem.slice(origem.indexOf('<style>'));
    expect(css).toMatch(/data-selecionada\] \{\s*background: var\(--tl-color-overlay-hover\)/);

    const semSelecao = render(LinhaFaixa, {
      props: { id: 'faixa-1', titulo: 'Fio de Luz', aoTocar: () => {} },
    }).body;
    expect(semSelecao).not.toContain('data-selecionada');

    const comSelecao = render(LinhaFaixa, {
      props: { id: 'faixa-1', titulo: 'Fio de Luz', selecionada: true, aoTocar: () => {} },
    }).body;
    expect(comSelecao).toContain('data-selecionada');
  });

  it('play do hover é preenchido', () => {
    expect(fonte()).toContain('nome="tocar" tamanho="pequeno" preenchido');
  });
});

describe('LinhaFaixa colunas', () => {
  const base = { id: '1', titulo: 'Faixa', artista: 'Vidro', album: 'Maré', aoTocar: () => undefined };

  it('sem selo de qualidade em nenhuma lista', () => {
    const { body } = render(LinhaFaixa, { props: base });

    expect(body).not.toContain('data-tier');
    expect(body).not.toContain('MAX');
  });

  it('em colunas, artista e álbum viram colunas próprias e o número some', () => {
    const { body } = render(LinhaFaixa, { props: { ...base, colunas: true, numero: null } });

    expect(body).toContain('coluna-artista');
    expect(body).toContain('coluna-album');
    expect(body).toContain('data-colunas');
    expect(temClasse(body, 'artista')).toBe(false);
  });

  it('sem colunas, o artista fica sob o título', () => {
    const { body } = render(LinhaFaixa, { props: base });

    expect(temClasse(body, 'artista')).toBe(true);
    expect(body).not.toContain('coluna-artista');
  });

  it('não exibe ícone Master na listagem de faixas (só explícito)', () => {
    for (const tier of ['hi_res', 'hi_res_192']) {
      const { body } = render(LinhaFaixa, { props: { ...base, tier, explicito: true } });

      expect(body).not.toContain('aria-label="Master"');
      expect(body).toContain('aria-label="Conteúdo explícito"');
    }
  });

  it('em colunas o artista é link para a página do artista, fora do botão da faixa', () => {
    const { body } = render(LinhaFaixa, { props: { ...base, colunas: true, artistaId: 'art-9' } });

    expect(body).toContain('href="#/detail/art-9?tipo=artist"');
    const botao = body.slice(body.indexOf('tocar-info'), body.indexOf('</button>', body.indexOf('tocar-info')));
    expect(botao).not.toContain('href=');
  });

  it('sem a coluna de álbum, a linha não a desenha mesmo em colunas', () => {
    const { body } = render(LinhaFaixa, { props: { ...base, colunas: true, mostrarAlbum: false } });

    expect(body).toContain('coluna-artista');
    expect(body).not.toContain('coluna-album');
  });

  it('coração preenchido e clicável quando a biblioteca marca a faixa como salva', () => {
    const { body } = render(LinhaFaixa, {
      props: { ...base, colunas: true, favorita: true, aoFavoritar: () => undefined },
    });

    expect(body).toContain('aria-label="Remover dos favoritos"');
    expect(body).not.toMatch(/botao-favorito[^>]*disabled/);
  });

  it('sem artistId o artista fica texto', () => {
    const { body } = render(LinhaFaixa, { props: { ...base, colunas: true } });

    expect(body).not.toContain('artista-link');
  });

  it('play aparece na primeira célula da faixa, não sobre a capa', () => {
    const css = fonte();

    expect(css).toContain('.linha-faixa:hover .icone-play');
    expect(css).toContain('class="gatilho-numero"');
  });
});

describe('play sobre a capa', () => {
  const base = { id: '1', titulo: 'Faixa', aoTocar: () => {} };

  it('com capa o play fica sobre a miniatura e some o gatilho do número', () => {
    const { body } = render(LinhaFaixa, {
      props: { ...base, imagemId: 'aa-bb', images: { url: 'https://x/{id}/{size}.jpg', sizes: [80] } },
    });
    expect(temClasse(body, 'gatilho-capa')).toBe(true);
    expect(temClasse(body, 'sobre-capa')).toBe(true);
    expect(temClasse(body, 'gatilho-numero')).toBe(false);
  });

  it('sem capa o play continua na posição do número', () => {
    const { body } = render(LinhaFaixa, { props: { ...base, numero: 3 } });
    expect(temClasse(body, 'gatilho-numero')).toBe(true);
    expect(temClasse(body, 'gatilho-capa')).toBe(false);
  });
});

describe('filtro de explicit', () => {
  const base = { id: 'faixa-9', titulo: 'Faixa Quente', aoTocar: () => {} };

  it('o predicado só oculta explícito com o filtro ligado', () => {
    expect(ocultarExplicito(true)).toBe(false);

    filtrarExplicito.definir(true);

    expect(ocultarExplicito(true)).toBe(true);
    expect(ocultarExplicito(false)).toBe(false);
    expect(ocultarExplicito(null)).toBe(false);
  });

  it('com o filtro ligado o item explícito some da lista', () => {
    filtrarExplicito.definir(true);

    const { body } = render(LinhaFaixa, { props: { ...base, explicito: true } });

    expect(body).not.toContain('Faixa Quente');
    expect(temClasse(body, 'linha-faixa')).toBe(false);
  });

  it('com o filtro desligado o item explícito continua na lista', () => {
    const { body } = render(LinhaFaixa, { props: { ...base, explicito: true } });

    expect(body).toContain('Faixa Quente');
    expect(temClasse(body, 'linha-faixa')).toBe(true);
  });

  it('o filtro não esconde faixa limpa', () => {
    filtrarExplicito.definir(true);

    const { body } = render(LinhaFaixa, { props: { ...base, explicito: false } });

    expect(body).toContain('Faixa Quente');
  });
});
