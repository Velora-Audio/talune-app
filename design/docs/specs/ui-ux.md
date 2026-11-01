# UI/UX spec

Última atualização: 2026-11-01. **Estado: UI existe em branches, não na
linha principal.** O produto na linha principal segue sendo o CLI em
`talune-core/docs/specs/cli.md`. O mapa de telas do port (Windows WinUI 3
canônico, macOS SwiftUI) vive em [kit/port-contract](../kit/port-contract.md);
os componentes, em [kit/components](../kit/components.md).

## 1. Direção

Direção editorial própria: respiro amplo, capa grande, microinterações curtas e
tipografia forte.

- Estrutura e respiro próprios.
- Capa e faixa como herói.
- Tipografia, preto e ciano como estado e qualidade.

Regra: design do Talune vence referências de terceiros em cor,
tipografia e medida. Estudo de UI em
`docs/reference/tidalfast-blueprint/` informa, não normatiza. Fonte
única: Geist e Geist Mono; nenhuma outra família.

## 2. Princípios

1. Capa e faixa são o herói.
2. Controles somem, informação fica.
3. Foco de TV/teclado sempre visível.
4. Nada de vidro/blur gratuito; blur serve para legibilidade.
5. Movimento curto: 150–300 ms.
6. Uma ação primária por tela.

## 3. Tokens

Fonte canônica: [`tokens/talune.tokens.json`](../../tokens/talune.tokens.json)
(v3, com `size.sidebarRow`, `size.compactCard`, `size.exploreChip`,
`size.playerAction` e `size.nowPlayingCover`).
Nenhuma tela declara valor literal.

### Cor

Ciano ocupa menos de 5% da tela. Play, seleção e foco usam branco. A paleta
completa, com estados e badges, está em [visual-reference](visual-reference.md)
e em [color](../color.md).

### Tipografia

- Fonte do Talune: Geist e Geist Mono; nenhuma outra família.
- Escala: 12/14/16/20/24/32/48; line-height 16/20/24/28/36/40/60.
- Label: 10–12, uppercase, tracking 0.12em.

### Espaço

Escala 4/8/12/16/24/32/48/64. Grade: rail 240, top bar 56, player 88, fila
360, padding 20, gap 40, linha 48.

## 4. Telas planejadas

| Tela | Conteúdo | Fonte de dados |
| --- | --- | --- |
| Login | botão “Entrar com TIDAL”; abre navegador, retorno automático | `Auth::login` |
| Home | header com busca, abas Para você/Seleções dos Editores (`WIP`)/Uploads (`WIP`), fileiras de álbuns | v1/v2 catálogo |
| Explore | Em destaque, Gêneros, Humores, Décadas, New/Top/Vídeos; página de dados (`WIP` sem backend) | shelves |
| Busca | campo no topo, resultados em lista | `search` |
| Biblioteca | 10 abas (Mixes, Playlists, Álbuns, Faixas, Vídeos, Perfis, Compras, Salvar, Baixados, Uploads); Compras/Salvar/Baixados/Uploads `WIP` | coleções |
| Álbum | capa à esquerda, faixas à direita, “Tocar tudo” | `albums/{id}` |
| Now Playing | capa, metadados, badge de qualidade, progresso, transporte; 3 abas Letras/Créditos/Fila; letras e créditos `WIP` | `playbackinfo` + motor |
| Fila | painel lateral, reordenar, “Tocar agora”; abas Fila/Recentes | fila do motor |
| Ajustes | dispositivo de saída, qualidade, modo, Last.fm | `devices`, config |

## 5. Componentes

- `Cover`
- `TrackRow`
- `AlbumCard`
- `QualityBadge`
- `BitPerfectBadge`
- `ProgressBar`
- `TransportControls`
- `QueuePanel`
- `LyricsView`
- `FocusRing`

## 6. Mapeamento CLI → UI

O motor expõe hoje (via `talune-playback`): `play_queue` com
`PlayOptions { device, start_seconds, max_seconds }` e `list_devices`. A UI
consome o contrato `talune-protocol` pelo engine Windows ou pela FFI nas demais
plataformas.

Estado honesto obrigatório: o badge de bit-perfect mostra o formato real do
dispositivo (comparando o formato negociado, não o solicitado — ver
`talune-core/docs/specs/audio-engine.md`).

## 7. Motion

- Crossfade de capa: 300 ms.
- Zoom do fundo: 20 s, loop reverso (só com `prefers-reduced-motion: no-preference`).
- Entrada de painel: 200 ms.
- Hover/foco: 120 ms.

## 8. Acessibilidade

- Contraste mínimo 4.5:1.
- Foco visível em 3 px.
- Navegação completa por teclado.
- Labels em todos os ícones.
- TV: foco com escala 1.05 e borda ciano.

## 9. Estados

- Vazio, carregando, erro, offline, DRM, sem saída de áudio.
- Nunca spinner infinito; após 10 s oferecer retry.

## 10. Critérios de aceite

- Now Playing legível a 3 m em TV 1080p.
- Foco nunca perdido ao trocar de faixa.
- Nenhum controle sem foco de teclado.
- Badge de bit-perfect reflete o formato real.
