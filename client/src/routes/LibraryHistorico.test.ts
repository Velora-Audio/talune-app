import { readFileSync } from 'node:fs';
import { render } from 'svelte/server';
import { describe, expect, it, vi } from 'vitest';
import { HistoricoCompleto } from '../lib/historicoCompleto.svelte';
import type { LibraryHistoryEntry } from '../lib/ipc/types';
import LibraryHistorico, {
  horaDaExecucao,
  rotaDaExecucao,
  rotaDoAlbumHistorico,
  rotuloDoDia,
} from './LibraryHistorico.svelte';

vi.mock('../lib/tocador/Tocador.svelte', () => ({
  getTocador: () => ({
    tocarLista: () => Promise.resolve(true),
    faixaId: '',
    tocando: false,
  }),
  setTocador: () => {},
}));

const fonte = readFileSync(new URL('./LibraryHistorico.svelte', import.meta.url), 'utf8');

function execucao(playId: number, sobras: Partial<LibraryHistoryEntry> = {}): LibraryHistoryEntry {
  return {
    playId,
    trackId: String(1000 + playId),
    title: `Faixa ${playId}`,
    artist: 'Íris Cobalto',
    album: null,
    albumId: null,
    imageId: null,
    durationMs: 200_000,
    playedAt: new Date(2026, 10, 9, 20, 60 - playId).getTime(),
    ...sobras,
  };
}

function historicoCom(preparar: (historico: HistoricoCompleto) => void): HistoricoCompleto {
  const historico = new HistoricoCompleto({ listar: vi.fn() });
  preparar(historico);
  return historico;
}

function pagina(historico: HistoricoCompleto) {
  return render(LibraryHistorico, { props: { historico } });
}

describe('helpers do histórico completo', () => {
  it('abre o álbum no detalhe existente e a faixa com ?faixa=', () => {
    expect(rotaDoAlbumHistorico('a/1')).toBe('/detail/a%2F1?tipo=album');
    expect(rotaDaExecucao(execucao(1, { albumId: 'a1' }))).toBe(
      '/detail/a1?tipo=album&faixa=1001',
    );
  });

  it('execução sem albumId não tem destino inventado', () => {
    expect(rotaDaExecucao(execucao(1))).toBeNull();
  });

  it('o dia sai em português do Brasil, no fuso local', () => {
    expect(rotuloDoDia('2026-11-09')).toContain('9 de novembro de 2026');
  });

  it('a hora da execução sai em 24 horas, no fuso local', () => {
    expect(horaDaExecucao(new Date(2026, 10, 9, 8, 5).getTime())).toBe('08:05');
  });
});

describe('página de histórico completo', () => {
  it('não mostra título nem descrição, só o h1 invisível com a chave de foco', () => {
    expect(fonte).toContain(
      'biblioteca.historico.titulo',
    );
    expect(fonte).not.toContain('class="descricao"');
    expect(fonte).not.toContain('class="titulos"');
  });

  it('carrega a primeira página ao montar e usa Esqueleto, Falha e Vazio', () => {
    expect(fonte).toContain('historico.carregarPrimeira()');
    expect(fonte).toContain('<Esqueleto');
    expect(fonte).toContain('<Falha');
    expect(fonte).toContain('<Vazio');
  });

  it('carregando sem linhas mostra o esqueleto', () => {
    const { body } = pagina(historicoCom((h) => (h.carregando = true)));

    expect(body).toContain('Carregando histórico…');
    expect(body).toContain('data-variante="lista"');
    expect(body).not.toContain('Carregar mais');
  });

  it('falha mostra a mensagem com tentar de novo e não a lista', () => {
    const { body } = pagina(historicoCom((h) => (h.erro = 'banco indisponível')));

    expect(body).toContain('banco indisponível');
    expect(body).toContain('role="alert"');
    expect(body).toContain('Tentar de novo');
  });

  it('sem sessão mostra o convite de login, sem falha técnica', () => {
    const { body } = pagina(historicoCom((h) => (h.codigo = 'unauthorized')));

    expect(body).toContain('Entre para sincronizar sua coleção');
    expect(body).toContain('href="#/auth"');
    expect(body).not.toContain('Tentar de novo');
  });

  it('sem execuções mostra o vazio honesto', () => {
    const { body } = pagina(historicoCom(() => undefined));

    expect(body).toContain('Nada ouvido ainda');
    expect(body).not.toContain('Carregar mais');
  });

  it('agrupa por dia com h2 e <time>, e mostra faixas soltas como linhas simples', () => {
    const { body } = pagina(
      historicoCom((h) => {
        h.entradas = [
          execucao(3),
          execucao(2, { playedAt: new Date(2026, 10, 8, 22, 0).getTime() }),
        ];
      }),
    );

    expect(body).toContain('9 de novembro de 2026');
    expect(body).toContain('8 de novembro de 2026');
    expect(body.match(/<h2/g)).toHaveLength(2);
    expect(body).toContain('datetime="2026-11-09"');
    expect(body).toContain('Faixa 3');
    expect(body).not.toContain('class="album');
  });

  it('execuções seguidas do mesmo álbum viram cabeçalho de álbum com as faixas', () => {
    const { body } = pagina(
      historicoCom((h) => {
        h.entradas = [
          execucao(3, { albumId: 'a1', album: 'Maré de Vidro', imageId: 'alb/1' }),
          execucao(2, { albumId: 'a1', album: 'Maré de Vidro', imageId: 'alb/1' }),
          execucao(1),
        ];
      }),
    );

    expect(body).toContain('class="album');
    expect(body).toContain('Maré de Vidro');
    expect(body).toContain('href="#/detail/a1?tipo=album"');
    expect(body).toContain('href="#/detail/a1?tipo=album&amp;faixa=1003"');
    expect(body).toContain('Faixa 2');
    expect(body).toContain('Faixa 1');
  });

  it('capa pelo esquema local; sem imageId cai nas iniciais, nunca imagem quebrada', () => {
    const { body } = pagina(
      historicoCom((h) => {
        h.entradas = [execucao(2, { imageId: 'alb/1' }), execucao(1)];
      }),
    );

    expect(body).toContain('image%2F160%2Falb%2F1');
    expect(body.match(/<img/g)).toHaveLength(1);
    expect(body).toContain('class="iniciais');
  });

  it('com next_cursor oferece Carregar mais; sem, não', () => {
    const com = pagina(
      historicoCom((h) => {
        h.entradas = [execucao(1)];
        h.cursor = 'c:1';
      }),
    );
    const sem = pagina(historicoCom((h) => (h.entradas = [execucao(1)])));

    expect(com.body).toContain('Carregar mais');
    expect(sem.body).not.toContain('Carregar mais');
  });

  it('falha ao carregar mais fica abaixo da lista, que continua na tela', () => {
    const { body } = pagina(
      historicoCom((h) => {
        h.entradas = [execucao(1)];
        h.cursor = 'c:1';
        h.erroMais = 'timeout';
      }),
    );

    expect(body).toContain('Faixa 1');
    expect(body).toContain('timeout');
    expect(body).toContain('Tentar de novo');
  });

  it('cada execução tem play pela fila, na ordem do dia', () => {
    expect(fonte).toContain('tocador.tocarLista');
    expect(fonte).toContain('idsDoDia');
    expect(fonte).toContain("comum.reproduzir-titulo");
    expect(fonte).toContain('class="tocar"');
  });

  it('não infere nada além de agrupar: sem contagem de faixas do álbum nem cobertura', () => {
    expect(fonte).not.toContain('itemCount');
    expect(fonte).not.toContain('cobertura');
    expect(fonte).not.toContain('{@html');
  });
});
