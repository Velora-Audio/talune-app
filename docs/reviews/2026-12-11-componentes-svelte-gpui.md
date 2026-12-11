# Componente a componente: Svelte × GPUI — 2026-12-11

Rodada dupla: 4 agentes `muse-ember-1.1 #max` via `muse exec` +
Workflow com 4 filhos + síntese (mesmos 4 grupos). Todos leram os corpos
inteiros dos dois lados. Fontes: relatórios em `/tmp/cmp-*.md.out` (exec) e
o índice do Workflow desta sessão.

## Contagens

| Grupo | Componentes | BATE | PARCIAL | NÃO-BATE |
|---|---|---|---|---|
| comum | 23 | 0 | 11 | 12 |
| player+fila | 17 | 0 | 7 | 10 |
| nav/janela/config | 22 | 1 | 7 | 14 |
| rotas | 22 | 0 | 11 | 11 |
| **Total** | **84** | **1** | **36** | **47** |

O único BATE é o `Simbolo.svelte` (path idêntico, só o tamanho 24px).
Tudo o resto é parcial (existe equivalente inline no monolito `shell/mod.rs`)
ou ausente. Causa estrutural apontada pelos dois métodos: o GPUI não tem
componentes reutilizáveis — são `div`s ad hoc na shell.

## NÃO-BATE completos (ausentes no GPUI)

- comum: Dialogo, DialogoCapa, Esqueleto, Falha, Filtros, FolhaEmbaralhar,
  GradePaginada (a grade atual é trilho rolável), HeroContinuar, MenuContexto,
  ModalCompartilhar, CabecalhoArtista (fundido no Detail genérico).
- player/fila: Progresso (seek), Volume real, FolhaQualidade, PainelLetras
  (sincronia/seek), PlayerPill, PlayerFlutuante, BotaoSalvarFaixa,
  CrossfadeControle, IconeMaster, Trilho-slider.
- nav/config: BotaoHistorico (pilha de 60 + Alt+setas), PastaArvore (CRUD de
  pastas), BarraTitulo/BotoesJanela (só Windows no Svelte — fora do alvo
  Linux), FaixaPopular, LancamentoDestaque, DangerAction, DeviceList,
  SettingSlider, SettingsSearch, SettingsSkeleton, SettingsEmpty.
- rotas: ArtistSection, Atividade (conteúdo), CarregandoRota (skeleton),
  Creditos (conteúdo), Feed (agrupado), LibraryHistorico,
  LibraryRecenteAlbum, LibraryRecentes, Video (player).

## PARCIAIS com maior diferença (top 10 consolidado)

1. **Detail** — Svelte despacha artista/álbum/playlist com edição, capa e
   créditos; GPUI é um `detail()` genérico com capa fixa 224px.
2. **Search** — Svelte busca remota com escopo/filtros/top-hit; GPUI filtra
   os rails da Home por substring.
3. **Cartao** — falta play-on-hover de 36px, capa fluida por colunas e
   artista/vídeo por tipo (este último já entrou na rodada wonder).
4. **LinhaFaixa** — faltam equalizer de tocando, menu de contexto, capa
   tocável de 80px e colunas Artista/Álbum.
5. **PlayerBar/Controles** — só o play clica; shuffle/anterior/próxima/repeat
   são ícones estáticos, sem estados nem painéis.
6. **TocandoAgora** — Svelte é diálogo com fundo borrado e abas; GPUI é
   página simples com capa vazia de 320px.
7. **PainelFila** — sem seções Histórico/Atual/Próximas, drag, menu e origem.
8. **Sidebar** — sem seções Playlists/Recentes do usuário, contagens e capas.
9. **Settings** — sem as 7 seções, busca e componentes Setting* (row com
   descrição/erro, toggle visual, segmented com teclado).
10. **Home/Explore/Library** — reutilizam `home_rails`; faltam hero,
    convite de login, limites próprios e o hub da Coleção.

## Próxima ordem de ataque

Componentizar a shell (`Botao`, `Cartao`, `LinhaFaixa` como funções puras
reutilizáveis), Search real, Feed agrupado, Controles do player funcionais,
TocandoAgora como overlay e Settings por seções — nesta ordem.
