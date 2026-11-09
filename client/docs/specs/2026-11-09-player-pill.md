# Spec — Player pill central (mini-player desktop)

Data: 2026-11-09. Status: implementada em 2026-11-09; escolhas das perguntas
abertas registradas em [docs/status.md](../status.md).
Escopo: só UI desktop (Windows WebView2, macOS WKWebView). Sem código nesta spec. Sem mudança de contrato, core, áudio ou token nesta spec.

## 1. Objetivo

Trocar a barra atual de três zonas (`PlayerBar` em largura total) por uma pill flutuante central, com hierarquia inspirada no mini-player do Apple Music web (só hierarquia; sem asset, marca ou cópia de código da Apple):

- Esquerda: transporte (embaralhar, anterior, tocar/pausar, próxima, repetir).
- Centro: LCD com capa pequena, título, linha artista — álbum, linha de origem da fila, progresso fino embutido na borda inferior da pill.
- Direita: selo de qualidade, letra, fila, volume com slider horizontal.

Referência: tentativa de leitura de `https://music.apple.com/br/new` retornou só casca JS (sem player no HTML). Hierarquia descrita a partir do comportamento conhecido do Apple Music web/macOS. Mocks locais em `talune-design/docs/mocks` (bases, não canônicas) já antecipam pill com progresso na borda inferior e selo de qualidade à direita.

## 2. Regras duras (ADR 0005, R1–R8)

- R1: pill envia intenções (`alternar`, `anterior`, `proxima`, `embaralhar`, `repetir`, `seek`, `volume`, `mudo`, `abrir fila/letra/qualidade`) e exibe o que o core devolve. Nenhum `if` de regra de produto no Svelte.
- R2: nada derivado na UI. Título, artista, álbum, tier do selo, `repeat`, `shuffle`, volume efetivo e trava chegam tipados do core. UI só formata texto e i18n.
- R3: verdade no core. Fila, repeat, shuffle, volume e qualidade sobrevivem a fechar o app sem depender da pill.
- R4: otimismo só visual com prazo (seek arrastado, volume arrastado). Expira na confirmação ou timeout. Nunca persiste.
- R5: um botão = uma intenção 1:1 com método do wire via comando Tauri. Sem combinar chamadas no shell.
- R6: regra que valeria em TV/mobile vai para o core, não para a pill.
- R7: na dúvida, vai para o Rust.
- R8: campo ausente no contrato = controle desabilitado com motivo, nunca simulado. Vale hoje para favoritar, reticências, letra e dispositivo.

## 3. Hierarquia proposta

Contêiner: `PlayerFlutuante` (centraliza) > `PlayerBar[variante=completa]` (pill). A pill usa `container: tocador / inline-size` (já existe). Breakpoints por container query, não por viewport. Tempos de progresso exibidos no hover/foco do LCD; fora disso, só a barra fina.

### 3.1 Desktop largo (pill cheia)

Ordem visual e de tab:

1. LCD: capa (`FaixaAtual` capa), bloco de texto (título linkável, linha artista — álbum, linha origem `♪ Músicas` / `◉ título` linkável quando houver destino), ações de faixa (favoritar desabilitado, reticências desabilitado) ao lado do texto.
2. Transporte central (`Controles`): embaralhar, anterior, tocar/pausar em destaque, próxima, repetir. Todos `BotaoIcone`.
3. Direita: `SeloQualidade` SEMPRE visível quando há faixa (decisão do dono; ver §7), letra (desabilitado, motivo atual), fila (ícone Boxicons `queue`, `aria-pressed`/`aria-expanded` do painel), dispositivo (desabilitado, motivo atual), `Volume` horizontal (botão + `Trilho` horizontal + número).
4. Progresso: `Progresso` deixa de ser linha com tempos laterais e vira trilho fino sobre a borda inferior da pill (`inset-inline` com respiro, altura de trilho fino). Tempos decorrido/total aparecem em tooltip/área do LCD no hover ou foco do trilho. Slider continua operável por teclado (setas, PageUp/PageDown, Home/End via `Trilho`).
5. Erro de reprodução: linha `role=alert` abaixo do transporte; quando há erro, o progresso fino sai da conta (comportamento atual via `--progresso-exibivel: none`).

### 3.2 Desktop médio (pill compacta, container < limiar atual)

- LCD encolhe (título + artista em uma linha cada, origem em terceira linha só se houver espaço; senão, origem vira `title` do bloco).
- Transporte permanece completo e centralizado.
- Direita: selo + fila + volume-botão. Slider horizontal de volume recolhe para popup vertical (comportamento atual do `Volume`). Letra e dispositivo saem para overflow? Não: continuam visíveis mas podem colapsar para só-ícone sem rótulo (já são só-ícone). Se o container não couber, prioridade de corte: dispositivo, letra, número do volume, ações de faixa. Selo, fila e botão de volume nunca saem.
- Progresso fino permanece na borda inferior.

### 3.3 Desktop estreito (largura mínima de janela, token `windowMinWidth`)

- Pill vira mini-pill: capa + título/artista (uma linha, ellipsis) + tocar/pausar + próxima. Todo o resto (transporte completo, LCD estendido, selo, fila, volume, progresso detalhado) acessível via expansão ou via telas dedicadas.
- Exceção do dono: com faixa tocando, o selo continua visível mesmo na mini-pill. Cabe ao design definir se ele ancora ao lado do título ou sobre a capa; a spec exige presença e foco alcançável, não posição exata.
- Sem faixa: estado `idle` atual (capa vazia, "Nada tocando", CTA entrar) permanece.

Semáforos macOS e controles de janela Windows: a pill é conteúdo central abaixo da barra de título/janela. Nada da pill invade a área de arrasto da janela nem os semáforos. Região de arrasto continua no shell; a pill tem `pointer-events` só sobre si.

## 4. Mapa componente atual → novo

| Atual | Novo | Ação |
|---|---|---|
| `PlayerFlutuante` (centraliza) | mantém | sem mudança estrutural |
| `PlayerBar` grid 3 zonas largura total | pill central `variante=completa`, grid LCD / transporte / direita | re-layout; manter `data-variante`, `data-estado`, `data-tier`, `aria-busy` |
| `FaixaAtual` (capa + título + artista + origem `♪`/`◉`) | LCD da pill | reaproveita integral; origem continua com `ROTULO_ORIGEM` oculto visualmente |
| `Controles` (5 botões) | transporte esquerdo da pill | reaproveita integral; ordem embaralhar, anterior, play, próxima, repetir |
| `Progresso` + `Trilho` (linha com tempos) | trilho fino na borda inferior + tempos no hover/foco | reaproveita `Trilho`; muda apresentação; manter `role=slider`, `aria-valuetext`, teclado, `aoPedir/aoConfirmar/aoCancelar` |
| `SeloQualidade` + `FolhaQualidade` (some em container < 56rem) | sempre visível com faixa | remover regra de `display: none`; selo vira item fixo; folha abre como diálogo ancorado |
| `Volume` (horizontal ≥ limiar / popup vertical) | direita da pill; horizontal no largo, popup no médio/estreito | reaproveita; aplicar decisões do dono: ícone de fila vira `queue`; duplo clique no ícone de volume = mudo; popup sem ícone interno |
| `BotaoIcone` fila (`fila` → `bx-list`) | fila (`queue` Boxicons) | trocar glifo `fila` para o `queue` do Boxicons; manter `foco=tocador-fila`, `pressionado`, rótulo "Fila" |
| Letra, dispositivo, favoritar, reticências | mantém desabilitados com motivo (R8) | nenhuma regra provisória |
| `Trilho` vertical do popup | popup vertical sem ícone de mudo interno | remover botão-ícone interno; mudo passa ao duplo clique no gatilho + teclado (tecla `M` quando o gatilho tem foco, a confirmar) |

Detalhe do duplo clique: clique simples no ícone de volume abre/alterna popup (médio/estreito) ou alterna mudo (largo, comportamento atual). Duplo clique sempre alterna mudo. Toque simples em alvo touch alterna popup; mudo por toque fica no slider/popup via teclado e via ação explícita a definir (ver perguntas).

## 5. Estados

- Sem faixa (`idle`): mini-pill com "Nada tocando", capa placeholder, CTA. Transporte e progresso desabilitados. Selo oculto (sem faixa não há tier; R8).
- Carregando (`atual === null`, faixaId presente): título "Carregando…", texto em cor atenuada, `aria-busy=true`, controles desabilitados até confirmação do core.
- Erro: `role=alert` com texto do core; progresso fino oculto; controles refletem o estado devolvido (não inferem retry).
- Volume travado/desconhecido: motivo textual do core (`motivoVolumeBloqueado`), slider `aria-disabled`, sem simulação. Erro de volume em `role=alert` dentro do popup.
- Guest/deslogado: pill toca preview se o core autorizar; sem faixa, CTA "Entre para ouvir na íntegra" (mock atual). Nenhuma decisão de catálogo na UI.
- `prefers-reduced-motion`: sem transição de largura/altura da pill, sem animação do popup (`animarPainel` já respeita; manter), polegar do trilho sem fade.

## 6. Acessibilidade

- Papéis: pill `region` com `aria-label` ("Reprodutor"); transporte `group`; progresso e volume `slider` via `Trilho` (manter `aria-label`, `aria-valuemin/max/now/text`, `aria-orientation` no vertical, `aria-describedby` para motivo/erro).
- Selo: botão com `aria-haspopup=dialog`, `aria-expanded`, `aria-label` com tier/rótulo ("Qualidade do áudio: …"). Folha como `dialog` com foco inicial dentro e Escape fechando com retorno de foco.
- Fila: botão com `aria-expanded` ligado ao painel; painel com `aria-label` e retorno de foco ao fechar.
- Teclado: ordem LCD → transporte → selo → letra → fila → dispositivo → volume → progresso fino. Foco sempre visível (anel `focus-ring`/`focus` por token). Trilhos: setas = passo, PageUp/PageDown = passo página, Home/End = extremos, Escape cancela arrasto. Atalhos globais (espaço, `M`) fora de escopo desta spec.
- Contraste: texto 4.5:1 mínimo (regra do design). Selo e tempos no hover validados contra o fundo da pill, incluindo tiers `lossy/lossless/hi_res/hi_res_192`.
- Toque: alvos mínimos por token de controle; popup de volume alcançável por toque sem hover.
- WebViews: sem API fora do WebView2/WKWebView; sem medição que quebre sem `ResizeObserver` (fallback = largura da janela).

## 7. Tokens novos necessários (pedido ao design, sem valor final)

Tudo por token; nenhum literal na UI. Pedidos ao `talune-design` (valores finais lá):

1. Largura máxima da pill e respiros do progresso embutido (`inset-inline`, altura do trilho fino, raio).
2. Limiares de container query da pill (largo/médio/estreito) — substituir o `56rem` provisório marcado `token-pendente`.
3. Largura do slider horizontal de volume na pill (hoje soma de `space` no cliente; virar token `size`).
4. Alvo de toque da pill vs `playerAction` atual (transporte precisa de alvo maior que 32px em touch sem quebrar desktop).
5. Cor de fundo/elevação da pill sobre conteúdo rolante (contraste do selo e dos tempos no hover).
6. Posição do selo na mini-pill estreita (ao lado do título ou sobre a capa) mantendo presença obrigatória.
7. Nome do glifo `queue` do Boxicons no `Icone.svelte` (troca de `bx-list`; confirmar licença/atribuição Boxicons).

## 8. Critérios de aceite testáveis

1. Com faixa tocando, o selo é visível e focável nas três larguras (largo, médio, estreito).
2. `Icone` `fila` renderiza o glifo `queue` do Boxicons; teste de unidade afirma o mapeamento.
3. Duplo clique no botão de volume alterna mudo em qualquer largura; clique simples mantém comportamento atual (mudo no largo, popup no médio/estreito).
4. Popup de volume não contém botão-ícone interno; mudo alcançável por teclado com o popup aberto.
5. Linha de origem permanece (`♪ Músicas` biblioteca/busca/seção, `◉ título` álbum) com link quando há destino; teste `origem.test` continua verde.
6. Progresso fino na borda inferior reflete `fracao` do core; tempos aparecem no hover/foco; teclado completo; `aria-valuetext` com "decorrido de total"; duração desconhecida mostra travessão e desabilita (R8).
7. Container queries (não viewport) comandam as três larguras; redimensionar só a pill troca de layout.
8. Nenhum literal visual novo (varredura `lint:css`/stylelint limpa); foco visível em todos os interativos; `prefers-reduced-motion: reduce` zera transições da pill e do popup.
9. Contraste de texto ≥ 4.5:1 nos quatro tiers, medido sobre o fundo da pill.
10. Windows (WebView2) e macOS (WKWebView): pill central sem colidir com semáforos/controles de janela; gate do cliente verde (`check`, `test`, `lint:css`).

## 9. Fora de escopo

- Contrato/wire, core (fila, repeat, previous, qualidade, volume efetivo), áudio nativo, shell Tauri, tokens finais.
- Habilitar favoritar, reticências, letra, dispositivo, seletor de dispositivo.
- Letra sincronizada, fila completa (ver spec do painel de fila), qualidade pedida, cast/dispositivos.
- Atalhos globais, media keys, touch gestures, mini-player mobile, TV.
- Assets, fontes, paleta, marcas ou qualquer cópia de material Apple/Boxicons além do uso do glifo por fonte.

## 10. Perguntas ao dono

1. Ordem esquerda/centro/direita: transporte à esquerda do LCD (Apple) ou transporte central com LCD à esquerda (atual)? Spec propõe LCD → transporte → direita; confirmar.
2. Tempos sempre visíveis no largo ou só no hover/foco? Proposta: só hover/foco para manter pill fina.
3. Mudo por toque sem duplo clique: onde fica a ação explícita (dentro do popup textual ou gesto longo)?
4. Tecla `M` com foco no volume como gesto de mudo: confirmar ou prefere só duplo clique + controle do popup?
5. Selo na mini-pill estreita: ao lado do título ou sobre a capa?
6. Corte no médio: confirmar prioridade (dispositivo → letra → número do volume → ações de faixa)?
7. Favoritar/reticências continuam na pill ou saem para menu da faixa? Hoje ocupam espaço ao lado do LCD.
