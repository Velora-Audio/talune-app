# Accent do sistema nos controles

Data: 2026-11-09. Revisão: 2026-11-10 (modo automático no macOS e leitura real no
Windows).

## Contexto

O acento da interface vinha só de `--tl-color-accent` (`#33FFEE`) do
`talune-design`. No macOS o usuário escolhe a cor de destaque em Ajustes do
Sistema, e o Talune ignorava essa escolha. Ícones e controles selecionados
(trilho de navegação, abas, filtros) continuavam ciano.

A primeira entrega lia `NSColor.controlAccentColor` sem olhar o modo. O dono
relatou que, com o accent no modo automático ("Multicolor"), o app aplicou um
azul que não é o teal do Talune nem o azul do macOS, o que pareceu bug; com uma
cor específica escolhida, a herança funcionava. A causa do azul está em
"Modo automático: mecanismo e evidência".

## Decisão

### Contrato do módulo (Rust)

- `ModoDoAccent::{Automatico, Especifico}` e a regra portátil
  `modo_pelos_defaults(Option<isize>)`: escolha presente no sistema é cor
  específica; ausente é automático. `0` conta como presente (vermelho), então a
  detecção não pode ser um teste de veracidade sobre o valor.
- `accent_publicavel(modo, Option<Cor>)` devolve `None` no modo automático e,
  no específico, aplica o limiar de contraste. `accent_atual()` combina
  `modo_do_sistema()` com `accent_do_sistema()`.
- `cor_dos_componentes(f64, f64, f64)` converte componentes normalizados para
  8 bits com saturação; é usada pelo AppKit e testável fora do Mac.
- A regra de contraste fica no Rust, não na UI (ADR 0005). WCAG 2.x:
  luminância relativa e razão mínima `LIMIAR_CONTRASTE = 3.0` (1.4.11,
  componente de interface não textual) contra `SUPERFICIE_MAIS_CLARA_DO_APP`
  (`#303036`), que espelha `--tl-color-surface-overlay`. O fundo mais claro é o
  pior caso; aprovado nele, o accent também passa nos fundos mais escuros do
  app. Sem accent do sistema ou abaixo do limiar, a decisão é `None` e a UI
  mantém o accent do design.

### Shell (Rust) — macOS

- `accent_do_sistema()` lê `NSColor.controlAccentColor()` pelo
  `objc2-app-kit` (feature `NSColorSpace` para a conversão), converte para sRGB
  e arredonda os canais para 8 bits.
- `modo_do_sistema()` lê `AppleAccentColor` do `NSUserDefaults` padrão pelo
  `objc2-foundation` (features `NSString` e `NSUserDefaults`; a crate já vinha
  na árvore do `objc2-app-kit`, então não entrou pacote novo no lock).
  A presença da chave decide o modo; o valor não é interpretado, porque a cor
  continua vindo do AppKit.
- No modo automático nada é publicado: `--tl-accent-sistema` é removida e o app
  cai no teal do design.
- Comando `accent_sistema` devolve `Option<"#RRGGBB">` em maiúsculas, lido do
  estado. A chamada ao AppKit e às preferências acontece só na main thread: no
  `setup` e em `WindowEvent::Focused(true)` da janela principal. Não há polling
  de cor; a reemissão `talune://accent` só sai quando o valor muda
  (`AccentPublicado` guarda o último). O comando não toca AppKit para não
  depender da thread do IPC.

#### Modo automático: mecanismo e evidência

- Não existe API pública do AppKit que informe "o accent está no automático".
  `controlAccentColor` sempre devolve uma cor; sem escolha do usuário, ela é o
  fallback azul da cor de catálogo `System controlAccentColor`.
- O sinal estável é `AppleAccentColor` no domínio global de preferências: o
  macOS grava a chave quando o usuário escolhe uma cor e não grava nada no
  Multicolor. Os valores conhecidos vão de `-1` (grafite) a `6` (rosa), sem
  documentação oficial da Apple; por isso só a presença é usada.
- `AppleHighlightColor` foi descartado: descreve o realce de seleção de texto,
  não o accent, e vale "Blue" tanto no Multicolor quanto no azul explícito.
- Validado nesta máquina (macOS 27.0.1, accent em Multicolor):
  - `defaults read -g AppleAccentColor` e o mesmo para `AppleHighlightColor`
    falham por chave ausente, e `NSUserDefaults.objectForKey` devolve `None`.
  - `NSColor.controlAccentColor` resolve `#007AFF`, enquanto `NSColor.systemBlue`
    resolve `#0091FF` nesta versão.
  - Sonda descartável em teste Rust devolveu `modo = Automatico`,
    `accent_do_sistema() = #007AFF` e `accent_atual() = None`.
  - Conclusão: o azul observado era o fallback `#007AFF` da cor de catálogo,
    mais escuro que o azul atual do sistema, e por isso parecia uma cor
    estranha ao Talune e ao macOS.
- Falta validar em Mac real, com accent específico: a presença de
  `AppleAccentColor`, o valor por cor, a transição automático ↔ específico com
  o app aberto e a conferência visual do teal no Multicolor. O
  `NSUserDefaults` atualiza sozinho quando outro processo muda a preferência; a
  leitura só acontece no próximo foco da janela principal.

### Shell (Rust) — Windows

- `accent_do_sistema()` usa `UISettings::new()` e
  `GetColorValue(UIColorType::Accent)` do `windows` 0.62, atrás de
  `cfg(windows)`. A feature `UI_ViewManagement` foi adicionada ao crate, que já
  puxa `UI` e `Foundation`; o RGB é usado e o alpha é ignorado.
- O Windows não tem equivalente ao Multicolor: a cor efetiva é sempre concreta,
  escolhida pelo usuário ou derivada do papel de parede, então
  `modo_do_sistema()` devolve `Especifico` e o filtro de contraste continua
  valendo. `None` acontece só quando a chamada WinRT falha, o que cai no accent
  do Talune.
- A chamada roda na main thread, como no macOS, porque os dois pontos que
  publicam o accent já estão nela.
- Não validado: o alvo do gate é macOS, então o build Windows e a leitura real
  no Windows ficam pendentes.

### UI

- `src/lib/ipc/accent.ts` escreve `--tl-accent-sistema` em
  `document.documentElement.style`. Ausente, removida: o fallback é o token do
  design. `ligarAccentSistema` assina `talune://accent` e faz a leitura inicial
  antes do mount; falha de IPC (navegador, Linux) remove a variável.
- `theme.css` deriva `--tl-accent-efetivo:
  var(--tl-accent-sistema, var(--tl-color-accent))` e
  `--tl-accent-efetivo-tint`. O token `--tl-color-accent` mantém o valor do
  design e continua sendo a origem em todo o resto.
- A reemissão com `null` (volta ao automático) remove a variável e o app volta
  ao teal sem recarregar.
- Optam pela variável: trilho de navegação (barra do item ativo e contagem),
  `BotaoSegmentado` (aba selecionada) e `Filtros` (chip selecionado e contagem).
  `Icone` herda a cor do controle por `currentColor` e não precisou mudar; o
  accent chega ao glifo pela cor do botão que o contém.
- Nenhuma transição nova. As transições desses controles já usam
  `--tl-motion-*` e são condicionadas a `prefers-reduced-motion: no-preference`.

### Preferências de Ajustes (2026-11-10)

Decisão do dono: dois interruptores em Ajustes › Aparência, sem campo no
wire. São preferências locais deste aparelho, no mesmo molde de
`efeitos`/`modoTocador`: `localStorage` por `PreferenciaLocal`
(`src/lib/configuracoes/preferenciaLocal.svelte.ts`), ligadas por padrão, sem
comando Tauri e sem tocar Rust.

- "Accent do sistema" (`aparencia.accent`, chave `talune.accent-do-sistema`):
  `accent.ts` guarda a última cor publicada pelo shell e escreve
  `--tl-accent-sistema` só com o interruptor ligado. Desligar remove a variável
  na hora e o app volta ao teal do design; ligar reaplica a última cor sem
  esperar novo foco. Vale para tudo que consome `--tl-accent-efetivo`.
- "Selo de qualidade" (`aparencia.selo`, chave `talune.selo-qualidade`):
  `SeloQualidade` não renderiza nada com o interruptor desligado, o que cobre a
  barra, a pill e as opções da `FolhaQualidade`.

Limite: o botão do selo é a entrada da `FolhaQualidade` no tocador, então com o
selo escondido a qualidade só muda em Ajustes › Áudio.

### Player e selo de qualidade (2026-11-10)

Decisão do dono: o accent do sistema vale também na barra do player e no selo de
qualidade, sob o mesmo interruptor "Accent do sistema".

- `Trilho` preenche com `var(--trilho-cor, var(--tl-accent-efetivo))`, tanto o
  preenchimento quanto o halo do polegar. Sem tier, ou com tier desconhecido, a
  barra de progresso e o volume ficam no accent efetivo.
- O tier `lossless` troca `--tl-color-quality-lossless` por
  `--tl-accent-efetivo` em `PlayerBar` e `PlayerPill` (`--trilho-cor`) e em
  `SeloQualidade` (`--selo-cor`). O token do design é o mesmo teal do accent, então
  com o interruptor desligado, no modo automático ou fora do macOS/Windows o
  resultado é idêntico ao anterior.
- `FolhaQualidade`: a opção marcada usa `--tl-accent-efetivo-tint` no fundo, o
  accent efetivo a 50% na borda e no ícone de marca.
- `lossy` (neutro), `hi_res` (dourado) e `hi_res_192` (dourado com `danger`) não
  mudam: a cor identifica o tier. Se todos os tiers seguissem o accent, a cor
  deixaria de distinguir qualidade. O texto do selo continua carregando o rótulo.
- Contraste: nenhuma regra nova na UI. O shell só publica a cor do sistema
  quando ela passa 3:1 contra `#303036`, a superfície mais clara do app; o fundo
  do player (`--tl-color-surface` misturado com `--tl-color-background`) é mais
  escuro que isso, então o accent publicado é sempre legível nele. Abaixo do
  limiar o shell não publica e o player cai no teal.
- "Selo de qualidade" continua independente: desligado, `SeloQualidade` não
  renderiza e a barra do player por tier segue pintada pelo trilho.
- `Controles`, `Progresso`, `Volume` e `BotaoIcone` não declaravam teal; eles
  herdam `--trilho-cor` pelo `Trilho` ou `currentColor`, e não precisaram mudar.

## Fora de escopo

- Troca de accent ao vivo com a janela em foco: a reemissão acontece no próximo
  foco da janela principal, quando o usuário volta dos Ajustes do Sistema.
- Demais superfícies com accent (`MenuContexto`, herói, faixa em reprodução,
  `PainelFila`, `LinhaFaixa`, `FolhaEmbaralhar`, controles de Ajustes e rotas):
  seguem no token do design. Migrar é trocar uma declaração por
  `var(--tl-accent-efetivo)`.
- Cores de tier fora do tocador (cabeçalho de álbum, linha de faixa, ícone
  Master): seguem nos tokens `--tl-color-quality-*`.
- Tiers `lossy`, `hi_res` e `hi_res_192` seguem a cor própria; só `lossless`
  acompanha o accent.
- A cor de foco (`--tl-color-focus`) e `--tl-color-accent-tint` globais não
  acompanham o sistema; só o controle selecionado usa o tint derivado.
- Linux e navegador seguem sem accent do sistema: `accent_do_sistema()` devolve
  `None`.
- Validação visual da troca de accent no Mac real e validação de build e leitura
  no Windows.

## Testes

- `accent.rs`: contraste preto/branco igual a 21, limiar dos dois lados do cinza
  (`#787878` cai, `#8C8C8C` passa), hex em maiúsculas, accent ausente, accent
  igual ao fundo e deduplicação de `AccentPublicado`.
- `accent.rs`, modo: `modo_pelos_defaults(None)` é automático, `Some(4)` e
  `Some(0)` são específicos, automático não publica o azul `#007AFF`, específico
  publica a cor escolhida, específico abaixo do limiar não publica e específico
  sem cor não publica.
- `accent.rs`, conversão: `0.5 → 128`, `0.25 → 64`, `1.0 → 255` e saturação de
  valores fora de `0..=1`.
- `src/lib/ipc/accent.test.ts`: aplica e remove a variável, leitura inicial,
  evento `talune://accent`, volta ao design quando a reemissão é `null` e
  fallback quando o IPC falha.
- `src/styles/theme.test.ts`: variáveis derivadas, token do design intacto e os
  três controles usando `--tl-accent-efetivo`.
- `src/lib/configuracoes/preferenciaLocal.test.ts`: padrão, leitura, gravação,
  ausência de armazém e falha de escrita.
- `accent.test.ts`: interruptor desligado ignora leitura inicial e reemissão;
  desligar remove a variável e ligar devolve a última cor.
- `SeloQualidade.test.ts`: preferência desligada não renderiza selo nem botão;
  `lossless` usa `--tl-accent-efetivo`.
- `theme.test.ts`, player: `PlayerBar`, `PlayerPill` e `SeloQualidade` com
  `lossless` no accent efetivo e os demais tiers intactos; `Trilho` e
  `FolhaQualidade` no accent efetivo; `Controles`, `Progresso`, `Volume` e
  `BotaoIcone` sem teal fixo.
- `settings.test.ts`: os dois interruptores, estado marcado e busca.
- `capabilities/main.json` e `commands.rs`: `allow-accent-sistema` na lista
  fechada, conferida por `capability_grants_exactly_the_declared_commands`.
