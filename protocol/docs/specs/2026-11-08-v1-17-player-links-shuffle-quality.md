# Spec — Player: links, tocar embaralhado, qualidade e ajustes de UI

Data: 2026-11-08. Status: **proposta, aguarda implementação.** Wire alvo:
1.17 (aditiva). Atual: 1.16.

Ordem: `talune-protocol` → `talune-core` → `talune-client`. Regra do
workspace (ADR 0005): o cliente só consome protocolo e core. Antes de
implementar qualquer item no cliente, conferir se o protocolo ou o core já
entrega o dado ou o método.

## 0. Revisão da entrega v1.16 (commits `1144b10`, `846386d`, `6bbddf3`, `2b8785c`)

Achados que entram nesta fatia:

| # | Onde | Problema | Correção |
| --- | --- | --- | --- |
| R1 | `talune-core/crates/talune-player/src/player.rs:253,274,287,297` | `set_queue`, `set_volume`, `set_mute` e `set_quality` esperam a thread do player com `rx.recv()` sem prazo, chamados de dentro do dispatch async. Player ocupado trava um worker do runtime | `recv_timeout` com prazo curto (ex.: 500 ms); no estouro, devolver `snapshot()` atual. Teste com player bloqueado |
| R2 | `talune-protocol/docs/specs/2026-11-08-v1-16-player-gaps.md` | Status ainda diz "aguarda implementação" | Marcar como implementada, com os commits |
| R3 | `talune-client` | Merge `939f6f6` de `origin/feat/boxicons-swap` dentro de `feat/client-playback`; o fluxo do repo pede rebase, não merge entre features | Decidir no PR: manter como está ou refazer como rebase antes do squash |
| R4 | raiz | `2b8785c` (ADR 0003 + `project-map.json`) está na branch `docs/TAURI-SVELTE-adr-0005-raiz`, que é de outro assunto | Mover para branch própria ou registrar no PR |

Já corrigido fora desta spec:

- Capa do player não carregava: `track_detail` devolvia o id da capa com `-`
  (`ab12-cd34-...`), e o molde de imagem espera `/`. Corrigido no core em
  `d48011e` (`fix(catalog): normalize track cover id to image path`): agora usa
  o mesmo `image_id` do resto do catálogo.

## 1. Contrato (talune-protocol, wire 1.17)

### 1.1 Links da faixa atual

`TrackDetail` hoje traz `artist` e `album` como texto, sem id. O player não
tem como levar ao álbum nem ao artista.

- `TrackDetail` ganha:
  - `album_id?: string`, id do álbum no catálogo;
  - `artists?: [{ "id": string, "name": string }]`, na ordem da API.
- `artist` (texto) continua para cliente antigo.
- Fixture `track` com dois artistas e `album_id`.
- Implementação: `TrackDetail.artists` é lista omitida quando vazia
  (`TrackArtist { id, name }`); `album_id` e `artist_id` já existiam no tipo e
  no schema. Fixture `responses/track.detail.json` atualizada. Itens de
  catálogo já carregam `artist_id` e `album_id`.

### 1.2 Tocar embaralhado

Hoje o cliente monta a fila e chama `queue.shuffle`. Se algo já está
tocando, o core ancora na faixa atual: clicar de novo no botão de
embaralhar recomeça a mesma música.

- `PlayParams` ganha `shuffle?: bool`.
- Com `shuffle: true`, o core embaralha `tracks` com seed nova a cada
  chamada, sem pivô, e começa na primeira faixa da ordem embaralhada. `index`
  é ignorado. `queue.get` devolve `shuffled: true` e guarda a ordem original
  para `queue.unshuffle`.
- Duas chamadas seguidas com a mesma lista dão ordens diferentes, salvo
  colisão de seed.
- Implementação: `PlayParams.shuffle?` (schema e `payloads`), fixture
  `requests/play.shuffle.json`. `shuffle: false` ou ausente mantém o `play`
  anterior. Com `shuffle: true` e `source`, o `source` segue valendo.

### 1.3 Formato servido para o badge

O badge precisa de bits e taxa da faixa servida.

- Conferir se `status` já expõe `format` (`sample_rate`, `bits`) e
  `bit_perfect`. Se expõe, nada muda no contrato. Se não, `status` ganha esses
  campos opcionais, iguais aos de `track.started`.

### 1.5 Shuffle sem pivô, tier 24/192 e tier de catálogo

- `queue.shuffle.params.pivot` aceita `null` explícito, distinto de ausente.
  Ausente: a faixa atual ancora quando há reprodução. `null`: sem âncora; a
  primeira faixa da ordem varia com a seed. Fixture
  `requests/queue.shuffle.no-pivot.json`. É o caminho de "tocar embaralhado"
  enquanto `play.shuffle` (§1.2) não existe.
- `quality_tier` ganha o valor `hi_res_192` (24 bits e taxa de 176,4 kHz ou
  mais), nos enums de `status` e `track.started`. `hi_res` continua para os
  demais formatos acima de 16 bits ou 48 kHz. O cliente compara com
  `quality_tiers`, nunca deriva do rótulo.
- `quality_label` de tier `lossy` é `AAC 320 kbps` (HIGH) ou `AAC 96 kbps`
  (LOW). FLAC mantém o rótulo de formato.
- `CatalogItem.quality_tier?` (`lossy`, `lossless`, `hi_res`) deriva de
  `quality` no core. A API não informa taxa de amostragem no item; `hi_res_192`
  só aparece no tier da faixa em reprodução.

### 1.4 Fixtures e versão

Fixtures novas e atualizadas para `track`, `play` (`shuffle`) e `status`
(se 1.3 mudar). `FakeDaemon` cobre os casos. Bump `PROTOCOL_MINOR` 16 → 17,
`CHANGELOG.md`, `docs/methods.md` e a tabela do ADR 0003 da raiz.

## 2. Core (talune-core)

1. `talune-api::catalog::track_detail` preenche `album_id` (`album.id`) e
   `artists` (`artists[]` com `id` e `name`; fallback `artist`). Testes com
   um e dois artistas.
2. `talune-engine-dispatch`: `play` com `shuffle: true` embaralha com seed
   aleatória sem pivô e toca a primeira da ordem; atualiza o estado de shuffle
   da fila. Teste: duas chamadas com seeds diferentes dão primeira faixa
   diferente (seed injetável no teste).
3. R1 (`recv_timeout`).
4. `cargo fmt`, `clippy -D warnings`, `test`, `build --release`.

## 3. Cliente (talune-client)

### 3.1 Player: título e artistas como links

- Título da faixa: link para `#/detail/<album_id>?tipo=album&faixa=<track_id>`
  (rota já existente via `destinoFaixaNoAlbum`). A página abre com a faixa
  selecionada e **não toca**.
- Artistas: um link por artista de `artists`, cada um com seu underline no
  hover/foco, separados por vírgula, para `#/detail/<id>?tipo=artist`.
- Sem `album_id` ou sem `artists` (core antigo), o texto aparece sem link.
  Não se infere id.

### 3.2 Lista de faixas: um clique seleciona, dois clicam tocam

- Na lista do álbum/artista, um clique (ou Espaço) só seleciona a linha.
  Duplo clique (ou Enter) toca via `queue_play_list` a partir da linha.
- A faixa vinda do `?faixa=` chega selecionada e com scroll até ela.

### 3.3 Botão de embaralhar na capa do disco

- Chama `play { tracks, shuffle: true }` (comando 1:1 novo, por exemplo
  `queue_play_shuffled`). Cada clique gera ordem nova no core. O cliente não
  sorteia nada.

### 3.4 Emojis

- Remover todo emoji de texto e de rótulo da UI (`src/**/*.svelte`,
  `src/**/*.ts`). Ícones vêm só da biblioteca Boxicons via `Icone.svelte`.
- Teste tripwire em `src/lib/ipc/boundary.test.ts` (ou irmão) que falha se
  aparecer caractere da faixa de emoji (`\p{Extended_Pictographic}`) em `src/`.

### 3.5 Botão play/pausa

- O ícone de play/pausa não fica centrado no círculo. Corrigir com grid
  `place-items: center` no botão redondo e caixa do glifo do Boxicons sem
  margem óptica herdada. Conferir o play, que tem centro óptico deslocado.
- **A confirmar com o dono:** o pedido diz "remover ícone de play/pausa
  (alinhamento na div redonda)". Esta spec lê como corrigir o alinhamento. Se
  a intenção é remover o botão de algum lugar (cards?), ajustar aqui.

### 3.6 Volume que se adapta ao espaço

- Com espaço na barra do player (container query no bloco da direita),
  clicar no ícone de volume expande a barra horizontalmente dentro do player.
- Sem espaço, abre o popover desacoplado para cima, igual ao da resolução da
  faixa (mesmo componente/posicionamento).
- Mudo continua neutro, sem cor de destaque. `volume_locked` e o motivo
  seguem como na v1.16.

### 3.7 Badge de qualidade abre o seletor

- Clicar no badge de qualidade do player abre um sheet no estilo do mock
  `labs/TAURI-SVELTE-LABS/UI-MOCKS/variante-d-sintese/componentes/sheet-embaralhar.html`:
  título "Qualidade de reprodução", uma opção por item de
  `hello.qualities` (`role="radio"`, ícone, título, subtítulo, check na
  marcada), marcada por `status.quality_requested`.
- Escolher chama `quality_set` (já existe); o sheet fecha e o player mostra o
  tier servido quando chegar. Erro aparece no sheet.
- Acessível: `role="dialog"`, `aria-modal`, foco preso, Esc fecha, foco volta
  ao badge. Só tokens; a tela de Configurações reaproveita o mesmo grupo de
  opções.

### 3.8 Cor do badge pela resolução

Seguir o mock `badge-qualidade.html`, por classe de resolução, a partir do
formato servido (`bits`, `sample_rate`, codec e `bit_perfect` do core):

| Classe | Condição | Cor |
| --- | --- | --- |
| `low` | codec com perda (AAC) | `--tl-color-quality-low` |
| `res-16` | 16 bits | mistura de accent com texto secundário |
| `res-24-48` | 24 bits, até 48 kHz | `--tl-color-accent` |
| `res-24-96` | 24 bits, até 96 kHz | `--tl-color-quality-hi-res` |
| `res-24-192` | 24 bits, acima de 96 kHz | hi-res misturado com danger |
| `bitperfect` | `bit_perfect = true` | fundo texto primário |

- Texto do badge: `quality_label` do core. A cor é só apresentação do formato
  tipado; o cliente não decide tier.
- Tokens novos para as misturas, se faltarem, entram primeiro em
  `talune-design`.
- A barra de progresso segue a mesma cor.

### 3.9 Testes e gate

Vitest para links (com e sem `album_id`/`artists`), seleção vs. duplo clique,
shuffle chamando o comando novo, tripwire de emoji, classe do badge por
formato e sheet de qualidade (abre, marca, escolhe, fecha). Gate:
`npm run check`, `npm run test`, `npm run lint:css`; `src-tauri` com
`CARGO_TARGET_DIR=C:/tleng/client-gate`: `fmt`, `clippy -D warnings`, `test`.

## 4. Fora de escopo

- Escopo de embaralhar do mock (top do artista, disco, coleção, semente
  visível): o mock serve só de modelo visual para o sheet de qualidade.
- Buffer progressivo de BTS.
