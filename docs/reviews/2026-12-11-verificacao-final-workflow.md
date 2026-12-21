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

Crates plugados (path deps, cada um no seu git): `talune-api`,
`talune-player`, `talune-playback`, `talune-protocol` (1.30),
`talune-audio-interface`, `talune-library` (core), `talune-engine-dispatch`,
`talune-engine-pipe`, `talune-audio-linux`, `talune-audio-session`.
Unificação: rusqlite 0.32→0.43 nos dois crates do core que o usavam
(commit `c73bf98` no talune-core, 307 testes verdes), resolvendo o
conflito de `libsqlite3-sys`. Conteúdo real ligado: stats da biblioteca
do core (`Library::stats`) na tela Coleção.
Fora por natureza: `talune-cli` (binário, não biblioteca),
`talune-windows/apple/android` (casca de plataforma, fora do alvo Linux)
e `talune-design` (tokens gerados; já consumidos via CSS→tokens.rs).
