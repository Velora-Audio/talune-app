import { describe, expect, it } from 'vitest';
import { FRAG_EN, FRAG_ES, FRAG_PTB } from './telas-a';

const OBRIGATORIAS = [
  'crossfade.titulo',
  'crossfade.descricao',
  'crossfade.rotulo',
  'crossfade.desligado',
  'crossfade.valor',
  'crossfade.bitperfect',
  'crossfade.erro',
  'fila.rica.pular',
  'fila.rica.restaurar',
  'fila.rica.bloquear',
  'fila.rica.desbloquear',
  'fila.rica.erro',
  'share.abrir',
  'share.titulo',
  'share.nota',
  'share.link',
  'share.copiar',
  'share.copiado',
  'share.incorporar',
  'share.fechar',
  'profile.titulo',
  'profile.seguidores',
  'profile.seguindo',
  'profile.playlists',
  'profile.vazia.titulo',
  'profile.vazia.corpo',
  'profile.erro',
  'profile.esqueleto',
  'profile.sem-nome',
  'letras.titulo',
  'letras.fechar',
  'letras.sync',
  'letras.nada',
  'letras.nada-corpo',
  'letras.offline',
  'letras.falha',
  'letras.vazia',
  'letras.instrumental',
  'letras.buscar',
  'cache.titulo',
  'cache.descricao',
  'cache.esvaziar',
  'cache.otimizar',
  'cache.ocupado',
  'cache.esvaziado',
  'cache.otimizado',
  'cache.erro',
  'creditos.titulo',
  'creditos.aba-creditos',
  'creditos.aba-info',
  'creditos.sem-review',
  'creditos.bio',
  'creditos.erro',
  'creditos.esqueleto',
  'creditos.vazio',
  'video.titulo',
  'video.fechar',
  'video.creditos',
  'video.similar',
  'video.erro',
  'video.esqueleto',
  'video.similar-vazio',
  'notif.autostart.titulo',
  'notif.autostart.descricao',
  'notif.minimizado.titulo',
  'notif.minimizado.descricao',
  'notif.erro',
];

describe('fragmentos do lote A', () => {
  it('cobre todas as chaves do lote em PT/EN/ES, sem faltar nem sobrar', () => {
    for (const frag of [FRAG_PTB, FRAG_EN, FRAG_ES]) {
      expect([...Object.keys(frag)].sort()).toEqual([...OBRIGATORIAS].sort());
      for (const chave of OBRIGATORIAS) {
        expect(frag[chave]?.trim().length ?? 0, chave).toBeGreaterThan(0);
      }
    }
  });

  it('não colide com os prefixos do lote B', () => {
    const prefixosB = [
      'colecao.offline.',
      'sidebar.pins.',
      'pastas.',
      'salvar.',
      'playlist.capa.',
      'playlist.reordem.',
      'uploads.criar.',
      'dnd.',
      'home.tile.',
    ];

    for (const chave of OBRIGATORIAS) {
      for (const prefixo of prefixosB) expect(chave.startsWith(prefixo)).toBe(false);
    }
  });

  it('a nota do compartilhar quebra em duas linhas e o valor do crossfade interpola', () => {
    expect(FRAG_PTB['share.nota']).toContain('\n');
    expect(FRAG_EN['share.nota']).toContain('\n');
    expect(FRAG_ES['share.nota']).toContain('\n');
    expect(FRAG_PTB['crossfade.valor']).toContain('{s}');
    expect(FRAG_PTB['cache.esvaziado']).toContain('{total}');
    expect(FRAG_PTB['cache.otimizado']).toContain('{total}');
    expect(FRAG_PTB['cache.otimizado']).toContain('{bytes}');
  });

  it('segue o glossário pt-BR onde ele manda', () => {
    expect(FRAG_PTB['creditos.aba-info']).toBe('Informação');
  });
});
