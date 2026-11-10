# Coleção real na biblioteca

Data: 2026-11-09. Repo: `talune-client`. Wire: `talune-protocol` v1.8+ (aditiva).

## 1. Objetivo

A Coleção deixa de ser um placeholder e lista a biblioteca real do usuário pelo
contrato existente. A UI envia intenção e exibe o que o core devolve; não
consulta API, não infere campo e não simula item.

## 2. Shell

Comandos novos, cada um 1:1 com um método do wire:

| Comando | Wire | Parâmetros | Resultado |
| --- | --- | --- | --- |
| `library_query` | `library.query` | `kind`, `limit?`, `offset?`, `sort?` | `LibraryPage { items, total }` |
| `library_stats` | `library.stats` | nenhum | `LibraryStats` |
| `library_sync` | `library.sync` | `mode?` (padrão `full`) | `LibrarySync` |

- `library_query` repassa `kind` obrigatório; `limit`, `offset` e `sort` só
  entram no `params` quando presentes. O core valida faixa e degradação de
  `sort`.
- `LibraryItem` leva `type`, `id`, `title`, `subtitle`, `imageId`, `durationMs`,
  `explicit`, `quality`, `qualityTier`, `releaseDate`, `itemCount`,
  `trackNumber`, `volumeNumber`, `artistId`, `albumId`, `description` e
  `videoCoverId`. Nenhum campo de token, URL assinada ou segredo.
- `LibraryStats` leva `tracks`, `albums`, `artists`, `playlists`, `downloads` e
  `history`. `LibrarySync` leva as quatro contagens devolvidas pelo sync.
- `queue_play_list` recebe o `QueueSource` tipado (`kind`, `title`, `itemType`,
  `itemId`) e o repassa como `source` do `play`.
- Permissões `allow-library-query`, `allow-library-stats` e
  `allow-library-sync` na capability da janela, na mesma ordem de `COMMANDS`.
- O fake do shell responde às três intenções com o catálogo fake já existente,
  apenas para desenvolvimento local.

## 3. UI

Sob "Coleção" na sidebar, na ordem pedida pelo dono:

1. Adições recentes (`bx-history`)
2. Artistas (`bx-microphone-alt-2`)
3. Álbuns (`bx-album-covers`)
4. Músicas (`bx-music`)

O título "Coleção" é um link para a hub em `/library`. As demais áreas —
Mixes e rádios, Playlists, Vídeos, Compras, Salvar para depois e Baixados —
ficam na hub, em grade de atalhos, com a contagem de `library.stats` quando
houver. Não existe mais accordion, "Ver mais opções" nem a preferência
`talune.colecao-expandida`. Ver
`2026-11-09-colecao-hub-e-playlists-na-barra.md`.

As playlists do usuário saem do grupo Coleção e ganham seção própria na barra,
com capa quadrada e nome; recolhida, só a capa com nome acessível. A fonte é
`library_query` com `kind: "playlists"`, `sort: "added"` e `limit: 100`.

A página `/library/recentes` mostra uma seção por tipo (álbuns, artistas,
faixas e playlists), cada uma com `sort: "added"` e limite pequeno. O cliente
não mescla tipos porque `library.query` exige um único `kind`.

Rotas em `/library/:colecao`. Álbuns, Artistas, Faixas e Playlists usam o
contrato:

| Área | `kind` | Modo |
| --- | --- | --- |
| Álbuns | `albums` | grade de cartões |
| Artistas | `artists` | grade de cartões, perfis seguidos |
| Faixas | `tracks` | lista de faixas |
| Playlists | `playlists` | grade de cartões |

- Paginação incremental por `offset`: primeira página com `limit: 50`,
  `offset: 0`; "Carregar mais" pede `offset = itens.length` e para quando
  `itens.length >= total`.
- Ordenação pelo `sort` do contrato: `added`, `alphabetical`, `release` e
  `artist`.
- Estados: progresso do sync com Cancelar, carregando, erro com "Tentar de novo", convite de login quando o sync falha sem sessão, vazio honesto depois de sync ok e lista carregada. O total exibido é o `total` do contrato.
- Abrir a listagem sem sync anterior na sessão dispara `library_sync('full')` sozinho (via `src/lib/colecaoSync.svelte.ts`), com progresso e Cancelar, e só depois carrega a página. O botão passa a "Atualizar" em variante secundária; o vazio honesto só aparece depois de sync ok, e falha sem sessão vira convite de login. Ver revisão 2026-11-10 na §6.
- Tocar faixa da Coleção envia
  `source { kind: "library", title: "Músicas" }` no `play`, via
  `queue_play_list`.
- Contagens da sidebar vêm de `library_stats`, por `kind` e por `downloads`.
- A hub, a barra e as adições recentes têm testes de ordem, capa, contagem,
  rota ativa, estado recolhido e atributos ARIA.

## 4. Em construção

Mixes e rádios, Vídeos, Compras, Salvar para depois e Baixados não têm método no
contrato da biblioteca. Cada um renderiza "Em construção" com o motivo, sem
dado simulado e sem controle que não envia intenção.

## 5. Fora desta entrega

- Template de imagem em `library.query`: o contrato não o carrega, então a
  Coleção mostra o espaço de capa sem inventar URL.
- Normalização traço→barra em `urlDaCapa`/`urlDoVideoDaCapa`: continua como
  tolerância de fronteira, sem regra nova. A normalização dona mora no core
  (`cover_image_id` em `talune-library`, que valida por
  `image_limits::is_template_id`); a UI só exibe o que o core devolve.
- Aba de favoritos: `library.query` aceita `favorites`, mas o menu do dono não
  pede uma rota separada.
- Faixas internas de playlist: não existe tabela local por playlist.
- Filtros por download, qualidade e rótulo: o contrato ainda não os aceita em
  `library.query`.

## 6. Revisão 2026-11-10 (release/v1: auto-sync ao abrir)

Relato do dono contra o app real: Coleção travada em loading e áreas sempre
vazias. Achado: sem auto-sync, o banco vazio devolvia `items: []` e o único
gatilho era o botão. Decisão, seguindo a Fatia A de
[2026-11-10-auto-sync-colecao.md](../../talune-core/docs/specs/2026-11-10-auto-sync-colecao.md),
com o gatilho provisório no cliente:

- `src/lib/colecaoSync.svelte.ts`: estado da sessão (`desconhecido`,
  `sincronizando`, `sincronizado`, `falha`), single-flight, sem repetição
automática após falha, Cancelar por geração e `reiniciar` na saída da sessão
(`App.svelte`). `unauthorized` vira `exigeLogin`, nunca erro vermelho.
- A listagem prepara (`garantir` + `carregarPrimeira`) uma vez por visita,
  sem reler estado de carga no effect; o manual (`Atualizar`) sempre roda e
  recarrega a página e a hub.
- Atualizar em variante secundária; o `Vazio` perde a ação de sync. As
  estatísticas seguem de `colecaoSync.resposta`.
- A UI não ordena nem filtra: `sort` continua parâmetro do contrato e a
  ordem é a devolvida pelo core.

Pendente (fora desta etapa): single-flight e validação de `mode` no core,
`last_sync_ms` na wire e banco por usuário no composition root (bloqueio
descrito na spec de auto-sync §1.1).
