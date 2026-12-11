# Verificação final (Workflow) — Svelte × GPUI, 2026-12-11

Workflow de 4 filhos + síntese, re-verificando componente a componente
após as correções (ember + orquestrador). Anterior: 1 BATE / 36 PARCIAL /
47 NÃO-BATE. Agora: **1 BATE / 40 PARCIAL / 43 NÃO-BATE** (84).

| Grupo | Antes | Agora |
|---|---|---|
| comum (23) | 0/11/12 | 0/11/12 (melhora interna: `ui.rs`) |
| player+fila (17) | 0/7/10 | 0/8/9 (FolhaQualidade virou PARCIAL) |
| nav/config (22) | 1/7/14 | 1/9/12 (busca remota no CampoBusca) |
| rotas (22) | 0/11/11 | 0/12/10 (Feed agrupado real por mês) |

Ganhos reais: componentização (`Botao`/`Cartao`/`LinhaFaixa` em `ui.rs`),
busca remota `api.search`, Feed agrupado `api.feed`, selo de qualidade
clicável/persistente, sidebar recolhível, controles shuffle/repeat.

Restante principal: overlays e estados comuns (Dialogo, MenuContexto,
Esqueleto, HeroContinuar), seek/volume/letras sincronizadas no player,
BotaoHistorico/PastaArvore, Settings com 7 seções e rotas de conteúdo
(ArtistSection, Atividade real, Créditos reais, Library*, Video).

Crates plugados nesta rodada (path deps, cada um no seu git):
`talune-api`, `talune-player`, `talune-playback`, `talune-protocol`
(PROTOCOL 1.30 logado no arranque) e `talune-audio-interface` do
`Velora Audio/talune-core` + `talune-audio`. `talune-library` do core ficou
fora por conflito de `libsqlite3-sys` com a `talune-library` interna
(rusqlite 0.32 × 0.43) — registrado como pendência de unificação.
