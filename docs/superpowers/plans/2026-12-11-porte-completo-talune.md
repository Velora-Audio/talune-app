# Porte completo do Talune (Svelte → GPUI) — Plano

**Goal:** O Talune inteiro de `Velora Audio/talune-app/client/src` rodando em
GPUI, substituindo o Svelte — mesmas telas, mesmos comportamentos, dados reais
quando há sessão. Não é um esqueleto: cada rota vira uma View na shell.

**Spec:** [2026-12-11-talune-gpui-design.md](../specs/2026-12-11-talune-gpui-design.md)

## Matriz rota Svelte → View GPUI

| Rota Svelte | View GPUI | Dados | Estado |
|---|---|---|---|
| `Home.svelte` (abas Para você/Editorial/Uploads, hero, trilhos) | `View::Home` | `api.home()` / fake | shell pronta; abas e hero nesta rodada |
| `Explore.svelte` | `View::Explore` | `api.page_shelves` / fake | nova |
| `Feed.svelte` | `View::Feed` | `api.feed` / fake | nova |
| `Detail.svelte` (álbum/artista/playlist/mix) | `View::Detail` | `api.album*` / fake | nova (clique no card) |
| `Library*.svelte` + coleção (recentes/artistas/álbuns/músicas/mixes/playlists/baixados) | `View::Collection` | `api.collection` / fake | nova |
| `Search.svelte` | `View::Search` (busca da topbar) | `api.search` / fake | nova |
| `Settings.svelte` | `View::Settings` | settings locais | parcial (GPU/idioma) → completar seções |
| `Profile.svelte` | seção em Settings/Conta | `api.account` | nova |
| `Creditos.svelte` | `View::Credits` (no Detail) | `api.album_credits` | nova |
| `Queue.svelte`/`FilaPainel` | painel de fila lateral | engine queue | nova |
| `Auth.svelte` | tela Entrar | device flow (`--login`) | nova (botão dispara login) |
| `Atividade`, `Mixes`, `Uploads`, `Video`, `ViewAll`, `NaoEncontrada` | views próprias | api correspondente | por último |

## Componentes (client/src/components → GPUI)

Sidebar (swave + Boxicons bx-*), BarraNav (pills ‹ ›, busca 320, conta),
PlayerBar compacta 3 zonas + progresso, Trilho (cabeçalho + fileira),
Cartao (capa com iniciais, artista redondo, play no hover), LinhaFaixa
(nº, capa 40, título/artista, álbum, duração, coração), HeroContinuar,
Segmentado (abas com tint de acento), SeloQualidade, Volume, FilaPainel.

## Ordem de execução (autônoma)

1. Gate atual + commit do layout/Boxicons.
2. Roteador de Views: sidebar navega de verdade; card → Detail com track table.
3. Explore, Feed, Collection, Search com dados fake→reais (mesmo padrão da Home).
4. Settings completa (áudio/geral/aparência) gravando em settings.json.
5. Player real na UI: play/pause/next/prev ligados ao engine com a sessão.
6. Fila, Now Playing, Créditos, Profile/Atividade, resto.

Cada etapa: `nix develop --command ./scripts/check.sh` + janela Wayland +
commit. Modelos: ember `#max` no volume, spark-contributor `#xhigh` no difícil.
