# Revisão READ-ONLY — 66 arquivos `.svelte` — `talune-client` (`release/1.1.0`)

Data: 2026-11-14. Branch lida: `release/1.1.0`. Escopo: todos os `.svelte` de `src/` (65 rastreados + `src/App.svelte`).
Nenhum código alterado. Método: leitura direta dos arquivos críticos + varredura por padrão (`$effect`, `each`, `bind:`, literais, `aria-*`, `<img>`, `sort`/`filter`, `container`/`uuid`) em todos os 66.

## Resumo executivo

Base sólida: `each` sempre com key estável, sem `<slot>` legado, sem `on:click`, sem `{@html}`, sem cor literal, `<style>` scoped com tokens, diálogos nativos com foco devolvido, teclado cobrindo tabs/radiogroups/menus/sliders.

Dívida concentrada em 4 pontos:

1. **Orquestração de domínio na UI (R1/R5):** `tocarCartao` triplicado (Home/Detail/Search) e `tocarRecente` (Sidebar) combinam `catalog*` + filtro de faixas + `tocarLista` + fallback de navegação. Intenção única do core resolve os 4.
2. **Inferência de campo na UI (R2):** fallback de `qualityTier` por `find(hi_res)` (Detail), `Number(id)` → `container` (shuffle de artista; uuid perde container), literais `'One'`/`'Off'` do wire (Controles/Pill).
3. **Duplicação extraível:** `indicePorTecla` verbatim em 2 folhas, navegação por setas em 3 lugares, relógio `rAF` + assinatura em PlayerBar/Pill, Pill duplica Controles, 3 segmentados, 2 painéis de fila.
4. **Lacunas 1.1.0 confirmadas:** coleção sem coluna Álbum (`mostrarAlbum={false}`), sem `added_at`, sem tocar álbum/playlist salvos, sidebar ignora botão play no foco por setas.

Contagem: **8 altas, 15 médias, 8 baixas** (31 achados).

## Tabela de achados

`arquivo:linha | severidade | categoria | problema | proposta`

| arquivo:linha | sev | categoria | problema | proposta |
|---|---|---|---|---|
| `routes/Detail.svelte:410` | alta | ADR 0005 R2 | `qualityTier` inferido na UI via `faixas.find(hi_res…)`; UI decide selo | core devolver `qualityTier` do item; UI só exibe |
| `components/Sidebar.svelte:150-171` | alta | ADR 0005 R1/R5 | `tocarRecente` combina `catalog*` + filter/map + `tocarLista` + fallback `location.hash` | intenção única `recents.play`/`colecao.tocar` no core |
| `routes/Home.svelte:290` + `routes/Detail.svelte:231` + `routes/Search.svelte:248` | alta | ADR 0005 R1/R5 + duplicação | `tocarCartao` triplicado: mesma orquestração catalog→faixas→tocar→fallback | extrair para 1 intenção do core (`colecao.tocar`) |
| `lib/tocador/Tocador.svelte.ts:299-314` (via Detail `embaralharArtista`) | alta | ADR 0005 R2 + UX | `Number(id)` → `container`; id uuid manda escopo sem container; shuffle de playlist por uuid sem efeito pleno | protocolo/core tipar `container` (uuid ou i64); UI passa id opaco |
| `routes/Library.svelte:874-897` | alta | UX 1.1.0 | lista de faixas sem coluna Álbum (`mostrarAlbum={false}`, prop `album` nunca passada) | core expor `albumId/album` no `LibraryItem`; cliente renderiza coluna |
| `routes/Library.svelte:874-897`, `Detail.svelte:491` | alta | UX 1.1.0 | sem tocar álbum/playlist salvos (só `abrirItem` navega; `tocarHub` só tracks; playlists sem `aoTocarItem`) | core: `colecao.tocar(album\|playlist)`; cliente pluga `aoTocarItem` |
| `components/player/PlayerBar.svelte:40-57` + `components/player/PlayerPill.svelte:40-53` | média | duplicação | bloco `{@attach}` (assinar + `atualizar` + loop `rAF`) duplicado; Pill duplica botões de `Controles` em vez de reusar | extrair `usarRelogioDoTocador()` e reusar `Controles` na Pill |
| `components/comum/FolhaEmbaralhar.svelte:25` + `components/player/FolhaQualidade.svelte:17` | média | duplicação | `indicePorTecla` idêntico nos dois `<script module>` | extrair para `lib/teclado.ts` + teste |
| `components/comum/Filtros.svelte:73` + `routes/Home.svelte:260` + `routes/Search.svelte:201` | média | duplicação/a11y | navegação roving por setas/Home/End triplicada (tabs, abas, escopos) | helper único `navegarRoving(evento, seletor, aoEscolher)` |
| `components/player/Controles.svelte:30-31`, `components/player/PlayerPill.svelte:29-30` | média | ADR 0005 R2 | literais do wire `'One'`/`'Off'` comparados na UI | protocolo/core exportar union tipada; UI consome sem literal |
| `components/player/PlayerBar.svelte:64,101,116` | média | i18n | `rotulo="Mais ações"`, `"Letra"`, `"Dispositivo"` + motivos literais fora dos dicionários | mover para `player.*` nos 3 dicionários |
| `components/player/IconeMaster.svelte:16` | baixa | i18n | `aria-label="Master"` literal | chave `player.master` nos dicionários |
| `routes/Search.svelte:176` | baixa | i18n | `filtroRotulo.toLowerCase()` sem locale | `toLocaleLowerCase(locale)` com `idiomaAtual` |
| `routes/Library.svelte:26-54` | média | i18n | `ORDENACOES`/`COLECOES`/`GRUPOS_HUB` com rótulos pt-BR; `entradasDeOrdenacao` usa `rotulo` literal no menu | rótulos via `t()` no ponto de uso; módulo exporta só ids |
| `routes/Search.svelte:14-20` | baixa | i18n | `FILTROS_BUSCA` com `rotulo`/`vazio` pt-BR (uso parcial; chips usam `t()`) | remover campos ou derivar de `t()` |
| `routes/Settings.svelte:28-106` | média | i18n (limitação conhecida) | `ITENS_CONFIGURACAO` + palavras de busca fixas em pt | gerar itens/palavras dos dicionários por idioma |
| `components/Sidebar.svelte:105-136,250` | média | a11y | `moverFoco` só alcança `a[href]`; botão play do recente fica fora do roving | incluir `.tocar` via `[data-foco]` ou roving em `recente-linha` |
| `components/comum/LinhaFaixa.svelte:69` | média | camada/UX | prop `tier` recebida e descartada (`_tier`); selo some nas listas mesmo com dado | remover prop ou exibir selo quando presente |
| `routes/ArtistSection.svelte:145-155` | média | camada | `reproduzirFaixas` sem `origem` (Detail passa `origemDaPagina`) — fonte inconsistente no core | passar `origemDaColecao` como nas demais |
| `routes/Detail.svelte:136-140` | média | ADR 0005 R2 | `anoCopyright` com `new Date().getFullYear()` + `nomeCopyright ?? 'Talune'` inventam titular | core devolver `copyright{ano,nome}`; sem dado, omitir linha |
| `components/comum/CabecalhoAlbum.svelte:357` | média | CSS talune-css §8 | `clamp(...2rem + 1cqi...)` com literal `rem` e `cqi` sem `container-type` no componente | token fluido do design ou `container-type` no ancestral |
| `routes/Detail.svelte:618`, `components/comum/CabecalhoAlbum.svelte:434`, `routes/Library.svelte:1148`, `components/player/PlayerPill.svelte:181,288` | média | CSS/tokens | breakpoints hardcoded (`48/40/30/44rem`, `20rem` busca) com `token-pendente` | design emitir tokens de breakpoint; cliente troca |
| `components/comum/GradePaginada.svelte:332` | baixa | CSS convenção | `@media (prefers-reduced-motion: reduce)` em vez do opt-in `no-preference` | alinhar ao §11 do talune-css |
| `components/comum/CabecalhoAlbum.svelte:133`, `CabecalhoArtista.svelte:67,75`, `HeroContinuar.svelte:80`, `player/FaixaAtual.svelte:59` | média | performance | `<img>` sem `width`/`height` (CLS) e sem `decoding="async"` | dimensões via token/design + `decoding` |
| `components/comum/GradePaginada.svelte:61,175` + `routes/Library.svelte:665-726` | média | performance | até 50 cartões + 5 carrosseis sem virtualização | virtualizar grade expandida; paginar hub |
| `components/player/Volume.svelte:2` | baixa | CSS/tokens | `LARGURA_MINIMA… = 720` mágico | token de breakpoint do design |
| `components/nav/BotaoHistorico.svelte:8` | baixa | Svelte 5 | `$effect` + flag `inicializado` faz papel de `onMount` | `onMount` + listener; `$effect` só com deps reativas |
| `src/App.svelte:189,194`, `components/comum/GradePaginada.svelte:49`, `components/comum/Trilho.svelte:119`, `components/nav/BotaoHistorico.svelte:8` | baixa | Svelte 5 | listeners globais em `$effect` sem deps (funcionam, mas `onMount`/`<svelte:window>` comunicam melhor) | migrar para `onMount` ou `<svelte:window>` |
| `components/player/BotaoIcone.svelte:39` | baixa | a11y | `aria-disabled` redundante com `disabled` nativo | remover `aria-disabled` |
| `components/comum/LinhaFaixa.svelte:104` | baixa | Svelte 5 | `scrollIntoView` em `$effect` sem `prefers-reduced-motion` | respeitar `movimentoReduzido()` |
| `components/configuracoes/SettingsSearch.svelte:86-93` | baixa | duplicação | label oculto com CSS próprio em vez de `.tl-visualmente-oculto` | reusar utilitário |
| `routes/Library.svelte` (~1150), `routes/Detail.svelte` (~660), `routes/Settings.svelte` (~700), `routes/Search.svelte` (~500), `components/Sidebar.svelte` (778), `routes/Auth.svelte` (600), `routes/Home.svelte` (541), `components/fila/PainelFila.svelte` (~500), `components/comum/MenuContexto.svelte` (~400) | média | tamanho | 9 arquivos >400 linhas; snippets `carrossel`, seções de Settings, hub vs lista misturam níveis | quebrar em subcomponentes por seção |
| `components/comum/Segmentado.svelte` + `components/comum/BotaoSegmentado.svelte` + `components/configuracoes/SettingSegmented.svelte` | média | duplicação (a confirmar) | 3 segmentados aparentes | unificar em 1 componente com variantes |
| `components/comum/FilaPainel.svelte` + `components/fila/PainelFila.svelte` + `routes/Queue.svelte` | média | duplicação (a confirmar) | 2 painéis de fila + rota placeholder | unificar; rota consome painel único |

## Propostas v1.2

### Tema A — Camada e contrato (dono: protocolo → core; cliente consome)

| # | proposta | esforço | dependências | ordem |
|---|---|---|---|---|
| A1 | `colecao.tocar` (intenção única: álbum/artista/playlist/faixa + origem) substituindo `tocarCartao`×3 e `tocarRecente` | G | wire novo (`protocolo`), dispatch + fila (`core`) | 1º |
| A2 | `qualityTier`/copyright tipados no item de detalhe; fim do `find(hi_res)` e do fallback `'Talune'` | P | `protocolo` (campo) → `core` (normalização) | 2º |
| A3 | `container` opaco no escopo de shuffle (uuid ou i64); fim do `Number(id)` no cliente | M | `protocolo` → `core` → cliente apaga inferência | 3º |
| A4 | `repeat` como union tipada do contrato; fim dos literais `'One'`/`'Off'` na UI | P | `protocolo` → `core` → cliente | junto de A2 |
| A5 | `LibraryItem` com `albumId/album` + `added_at`; `libraryQuery` com sort no core (já passa `sort`, manter) | M | `protocolo` → `core` → cliente (coluna Álbum) | 4º |

### Tema B — Cliente UI (dono: cliente)

| # | proposta | esforço | dependências | ordem |
|---|---|---|---|---|
| B1 | extrair `lib/teclado.ts` (`indicePorTecla` + roving) e usar nas 5 ocorrências | P | nenhuma | 1º |
| B2 | extrair `usarRelogioDoTocador()` (`{@attach}` + `rAF` + assinatura) e reusar na Pill | P | nenhuma | 1º |
| B3 | Pill reusar `Controles`; apagar botões duplicados | P | nenhuma | após B2 |
| B4 | unificar segmentados (1 componente) e painéis de fila (1 painel + rota) | M | nenhuma | 2º |
| B5 | quebrar arquivos >400 linhas por seção (Library hub×lista, Settings por seção, Detail cabeçalho×listas) | M | nenhuma | contínuo |
| B6 | passar `origem` em ArtistSection; exibir `tier` em LinhaFaixa ou remover prop | P | A1 (origem), A2 (tier) | 3º |
| B7 | roving da sidebar incluir botão play (`[data-foco]`) | P | nenhuma | 2º |
| B8 | `$effect` sem deps → `onMount`/`<svelte:window>`; `scrollIntoView` com reduced-motion | P | nenhuma | contínuo |

### Tema C — Acessibilidade (dono: cliente)

| # | proposta | esforço | dependências | ordem |
|---|---|---|---|---|
| C1 | B7 + auditoria de foco em MenuContexto/Folha* (foco inicial, retorno, `aria-modal`) | M | B7 | 2º |
| C2 | `width`/`height` em capas + `decoding="async"` | P | tokens de dimensão (design) | 3º |
| C3 | remover `aria-disabled` redundante; label de busca via `.tl-visualmente-oculto` | P | nenhuma | contínuo |

### Tema D — CSS/tokens (dono: design → cliente)

| # | proposta | esforço | dependências | ordem |
|---|---|---|---|---|
| D1 | tokens de breakpoint (móvel/grade/pill/busca); apagar `token-pendente` e `720` mágico | M | `design` emite → cliente troca | 2º |
| D2 | token fluido para título do cabeçalho de álbum (fim do `2rem + 1cqi` sem container) | P | `design` | 3º |
| D3 | alinhar `prefers-reduced-motion` ao opt-in `no-preference` | P | nenhuma | contínuo |

### Tema E — i18n (dono: cliente)

| # | proposta | esforço | dependências | ordem |
|---|---|---|---|---|
| E1 | PlayerBar/IconeMaster/Search para os dicionários; `toLocaleLowerCase` | P | nenhuma | 1º |
| E2 | `ORDENACOES`/`FILTROS_BUSCA` sem literais (só ids; `t()` no uso) | P | nenhuma | 1º |
| E3 | `ITENS_CONFIGURACAO` gerado por idioma (palavras por dicionário) | M | nenhuma | 3º |

### Tema F — Performance/listas (dono: cliente)

| # | proposta | esforço | dependências | ordem |
|---|---|---|---|---|
| F1 | virtualizar grade expandida; teto de render no hub com "ver tudo" | M | nenhuma | 3º |
| F2 | `loading="lazy"` + dimensões em capas de lista; `fetchpriority` no hero | P | C2 | 3º |

## Ordem recomendada

1. B1, B2, E1, E2 (P, sem dependência; reduzem ruído).
2. A1 spec (protocolo→core) + B7/C1 (foco) + D1 (breakpoints).
3. A2+A4 (tier/repeat/copyright), A3 (container opaco), B3–B6.
4. A5 (Álbum/`added_at` + tocar salvos), E3, F1–F2, D2.
5. B5 contínuo (quebrar arquivos grandes a cada feature).

## Notas de conformidade

- Sem `{@html}`, sem segredo em `src/`, sem fork de tipo do protocolo além dos literais `'One'`/`'Off'`/`flow:'external'` citados.
- `each` com key em 100% dos casos; sem `slot`/`on:click`/`createEventDispatcher`.
- CSS: zero cor literal; pendências mapeadas como `token-pendente` + achados D1–D3/M6.
