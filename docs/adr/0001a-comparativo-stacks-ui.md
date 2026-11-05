# ADR 0001A — Comparativo de stacks de UI (documento permanente, não revoga o ADR 0001)

Status: proposto em 2026-11-05. Complementa o ADR 0001 sem revogá-lo.
Decisão vigente: Svelte 5 + Tauri 2. Este documento registra por que ela segue válida, o que a faria cair e como medir isso.

## 0. Como ler este documento

Escopo do 0.1: Windows 11, macOS 13+, Android, iOS 16.4+ e Android TV com D-pad e sem mouse. Núcleo em Rust (`talune-core`), áudio nativo em Rust (`talune-audio`), contrato versionado (`talune-protocol`). Regras inegociáveis: nenhum código GPL/AGPL no binário; nenhum segredo cruza para a UI; UI sem regra de negócio; acessibilidade com contraste 4.5:1, foco visível e leitor de tela; tokens compartilhados do `talune-design` gerados em CSS.

Convenção de evidência: cada afirmação não trivial termina com fonte entre parênteses. Data de acesso uniforme: 2026-11-05, salvo indicação contrária. O que não pôde ser confirmado em fonte oficial aparece marcado como [NÃO VERIFICADO].

## 1. Resumo executivo e recomendação

Recomendação: manter Tauri 2 + Svelte 5. Não trocar, não hibridizar agora.

Motivo em uma frase: é a única stack avaliada que cobre hoje os cinco alvos com licença permissiva, acessibilidade herdada do WebView do sistema, tokens CSS sem reescrita e shell Rust com empacotamento, assinatura e updater por plataforma.

Não há empate técnico. A distância para o segundo colocado (Flutter) é o custo de reescrever design system, frog pooling de dois runtimes e FFI permanente para um time de uma pessoa. A distância para o Makepad, o candidato mais interessante no longo prazo, é acessibilidade, texto/IME e maturidade: ele resolve renderização própria e TV sem WebView, mas não resolve leitor de tela, IME, texto complexo nem ecossistema, e troca CSS por DSL própria.

O que pode mudar essa conclusão está na seção 6, com números, não com opinião.

## 2. Pesos dos critérios

Soma 100. Justificativa de cada peso em uma linha.

| # | Critério | Peso | Por que este peso |
| --- | --- | --- | --- |
| C1 | Cobertura dos cinco alvos, inclui TV e D-pad | 20 | Sem os cinco alvos não há 0.1; TV é o filtro mais duro |
| C2 | Maturidade, ritmo de releases, risco de abandono | 12 | Time de uma pessoa não sustenta stack instável |
| C3 | Acessibilidade: leitores de tela por plataforma, IME, texto complexo, i18n e RTL | 15 | Requisito do produto; falha aqui corta público e loja |
| C4 | Integração com core Rust e áudio nativo: IPC, áudio sem WebView no caminho | 10 | Áudio hi-fi não pode depender de WebView |
| C5 | Desempenho com listas grandes (5 mil itens, spike S6) e animação | 10 | Biblioteca de música é lista longa com scroll e animação |
| C6 | Tamanho de binário e tempo de partida | 5 | Instalador pequeno importa, mas menos que funcionar em TV |
| C7 | Licença e conformidade, sem GPL/AGPL no binário | 12 | Regra eliminatória do produto; peso alto reflete veto |
| C8 | Ecossistema, hot reload e produtividade | 6 | Velocidade de iteração de um time unitário |
| C9 | Custo de reescrever tokens de design em CSS contra DSL própria | 4 | `talune-design` já gera CSS; reescrever é custo afundado evitável |
| C10 | Segurança: CSP, fronteira de segredo, superfície de ataque | 3 | Fronteira de segredo fora do WebView é invariante testável |
| C11 | Empacotamento, assinatura e updater por plataforma | 2 | Sem isso não há release; peso baixo porque todas as grandes têm |
| C12 | Risco de depender de uma só pessoa ou empresa | 1 | Relevante, mas já capturado em C2; aqui só o resíduo |

Licença (C7) é eliminatória: nota 0 em C7 desclassifica, independente do total.

## 3. Tabela comparativa

Notas de 0 a 5 por critério. Total ponderado em 100. A última coluna traz uma evidência por linha, com link; o detalhe por célula está nas seções 4 e 5 e nas fontes da seção 10.

| Stack | C1 20 | C2 12 | C3 15 | C4 10 | C5 10 | C6 5 | C7 12 | C8 6 | C9 4 | C10 3 | C11 2 | C12 1 | Total | Evidência em uma linha |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Tauri 2 + Svelte 5 (vigente) | 4 | 4 | 4 | 5 | 3 | 5 | 5 | 5 | 5 | 4 | 4 | 4 | 428 / 500 | 2.12.3 publicado em 2026-10-10 com correções iOS e Android ([Tauri releases](https://v2.tauri.app/release/tauri)) |
| Makepad | 3 | 2 | 1 | 5 | 5 | 4 | 5 | 2 | 1 | 3 | 2 | 1 | 294 / 500 | Toolchain própria para iOS, tvOS e Android existe, mas framework segue em desenvolvimento rápido ([README Makepad](https://raw.githubusercontent.com/makepad/makepad/refs/heads/main/README.md)) |
| Slint | 3 | 4 | 3 | 3 | 4 | 4 | 1 | 4 | 1 | 3 | 3 | 2 | 293 / 500 | Uso sem GPL exige licença royalty-free com atribuição e exclui embarcados, ou licença paga por assento ([Slint royalty-free 2.0](https://slint.dev/agreements/slint-royalty-free-license.pdf)) |
| Dioxus (webview + Blitz) | 2 | 3 | 2 | 4 | 3 | 4 | 5 | 3 | 4 | 3 | 2 | 2 | 287 / 500 | Caminho mobile padrão é WebView; Blitz nativo está em beta com bugs e lacunas ([Blitz README](https://github.com/DioxusLabs/blitz/blob/main/README.md)) |
| Flutter + Rust via FFI | 4 | 5 | 4 | 3 | 4 | 2 | 4 | 4 | 1 | 3 | 4 | 4 | 378 / 500 | FFI Dart/Rust funciona, mas fronteira impõe custo de marshalling, threads e tamanho ([guia Flutter+Rust](https://softwarepatternslexicon.com/rust/mobile-development-with-rust/cross-platform-development-with-rust-and-flutter)) |
| Compose Multiplatform | 3 | 4 | 4 | 2 | 4 | 2 | 5 | 3 | 1 | 3 | 3 | 3 | 322 / 500 | Android e iOS estáveis, web em beta, tvOS em beta no núcleo e TV real depende de fork comunitário ([estabilidade KMP](https://kotlinlang.org/docs/multiplatform/supported-platforms.html)) |
| Iced | 1 | 3 | 1 | 3 | 3 | 4 | 5 | 3 | 2 | 2 | 1 | 3 | 206 / 500 | Sem mobile de fato; FAQ responde "not really" para mobile ([Iced FAQ](https://jl710.github.io/iced-guide/faq.html)) |
| egui + eframe | 2 | 4 | 2 | 3 | 3 | 4 | 5 | 3 | 2 | 2 | 1 | 3 | 259 / 500 | eframe declara Web, Linux, Mac, Windows e Android, sem iOS nem TV ([egui GitHub](https://github.com/emilk/egui)) |
| GPUI | 1 | 2 | 1 | 3 | 4 | 4 | 4 | 2 | 2 | 2 | 1 | 2 | 196 / 500 | GPUI é Apache-2.0, mas app Zed é GPL e mobile só existe em forks comunitários iniciais ([Zed software overview](https://zed.dev/software-overview)) |
| Xilem e Masonry | 1 | 2 | 2 | 3 | 4 | 4 | 5 | 2 | 2 | 2 | 1 | 3 | 215 / 500 | Estado auto-declarado alfa; backend Android "não utilizável em geral" ([docs.rs xilem](https://docs.rs/xilem/latest/xilem/)) |

Leitura do total: Tauri+Svelte vence com folga; Flutter é o único vice com os cinco alvos, mas perde em licença prática, tokens e FFI permanente. Makepad e Slint empatam no número e perdem por motivos opostos: Makepad por maturidade e acessibilidade, Slint por licença e DSL.

Cortes em uma linha cada, para os que claramente não atendem os cinco alvos: Iced não tem mobile nem TV e declara software experimental. egui não cobre iOS nem TV com D-pad e carrega estética de modo imediato fora do padrão do produto. GPUI upstream é desktop, com iOS fechado como não planejado e mobile só em forks de terceiros. Xilem e Masonry estão em alfa, sem iOS e TV e com Android não utilizável em geral.

## 4. Seção por stack

### 4.1 Tauri 2 + Svelte 5 (stack vigente)

Como funciona: UI em Svelte 5 com runes compilada por Vite como SPA; shell Rust do Tauri serve o bundle no WebView do sistema e expõe comandos tipados via IPC. Sem SvelteKit, sem SSR, sem Node no runtime, sem Chromium embutido ([Tauri 2.0](https://v2.tauri.app/)).

Estado por alvo: Windows 11 via WebView2; macOS 13+ via WKWebView; Android e iOS via System WebView e WKWebView com plugins nativos em Kotlin e Swift; Android TV via mesma base Android com manifesto Leanback e atividade de TV, caminho demonstrado pela comunidade e aceito via PR de manifesto ([issue TV 10534](https://github.com/tauri-apps/tauri/issues/10534)). Versão estável de referência: núcleo 2.12.3 de 2026-10-10, com correções Android e iOS ([Tauri releases](https://v2.tauri.app/release/tauri)). Anúncio 2.12 confirma linha 2.x ativa e MSRV 1.90 ([anúncio 2.12](https://v2.tauri.app/blog/tauri-2.12)).

Pontos fortes reais: um código de UI para os cinco alvos; `talune-design` vira CSS consumido direto; shell Rust mantém capabilities, CSP e updater; binário mínimo de cerca de 600 KB e apps reais pequenos de poucos MB contra 80 a 200 MB do Electron ([comparativo Tauri x Electron](https://devtoolpicks.com/blog/tauri-vs-electron-indie-hackers-2026)); Svelte 5 entrega runtime pequeno, sem DOM virtual e reatividade explícita por runes ([guia Svelte 5 2026](https://dev.to/stacknotice/svelte-5-complete-guide-2026-5eb8)).

Pontos fracos reais: WebView fragmentado por plataforma e versão, com WebKitGTK no Linux como ponto fraco conhecido; foco, D-pad e leitor de tela dependem de ARIA correto e teste por WebView; iOS e Android exigem plugin nativo para background, Media3 e Now Playing; tipos Rust e TypeScript podem divergir sem geração e teste de drift; mobile Tauri ainda evolui a cada minor, com trajetória pública de beta a GA estimada por terceiros para 2027 [NÃO VERIFICADO] ([roadmap Tauri mobile](https://federicocalo.dev/en/blog/tauri-mobile-android-ios)).

Licença: núcleo MIT ou Apache-2.0; marca e logo com restrição separada CC-BY-NC-ND conforme README ([Tauri releases OSS](https://oss-tanbou.dev/en/oss/tauri)). Compatível com a regra sem GPL/AGPL.

Evidências: releases 2.12.x ([Tauri releases](https://v2.tauri.app/release/tauri)); anúncio 2.12 ([blog Tauri](https://v2.tauri.app/blog/tauri-2.12)); TV via manifesto ([issue 10534](https://github.com/tauri-apps/tauri/issues/10534)); Svelte 5 runes ([guia 2026](https://dev.to/stacknotice/svelte-5-complete-guide-2026-5eb8)).

### 4.2 Makepad

Como funciona: framework UI em Rust com renderização própria em GPU por shaders, DSL declarativa ao vivo e Studio para inspecionar e iterar sem recompilar. Mesma base de código para desktop, mobile e web, sem WebView no caminho ([README Makepad](https://raw.githubusercontent.com/makepad/makepad/refs/heads/main/README.md)).

Estado por alvo: Windows, macOS, Linux, Android, iOS, tvOS e WebAssembly aparecem como alvos com toolchain própria via `cargo makepad` ([README Makepad](https://raw.githubusercontent.com/makepad/makepad/refs/heads/main/README.md)). Revisão independente confirma Android, iOS e tvOS como alvos documentados, com ressalva de componentes não nativos ([revisão Console](https://console.dev/tools/makepad)). Versão de crates em 1.0.0 em 2025-05-13 para `makepad-platform`, mas desenvolvimento segue rápido com `work` como branch ativa ([lib.rs makepad-platform](https://lib.rs/crates/makepad-platform)). tvOS aqui significa Apple TV, não Android TV; Android TV precisa de verificação própria [NÃO VERIFICADO].

Pontos fortes reais: renderização própria elimina fragmentação de WebView; mesmo código nos cinco alvos sem camada web; desempenho GPU para listas e animação; binário sem Chromium; live design acelera iteração visual.

Pontos fracos reais: acessibilidade sem evidência oficial de leitor de tela, sem integração listada no AccessKit, que lista Bevy, egui, Freya, Slint e Xilem, mas não Makepad ([AccessKit](https://accesskit.dev/)); texto, IME, texto complexo, i18n e RTL sem documentação pública encontrada [NÃO VERIFICADO]; ecossistema pequeno e centrado em poucas pessoas; documentação de API considerada ausente por revisão independente ([revisão Console](https://console.dev/tools/makepad)); widgets com aparência não nativa por plataforma.

Licença: MIT ou Apache-2.0 ([makepad-widgets crates.io](https://crates.io/crates/makepad-widgets/0.6.0)). Compatível.

Evidências: README ([Makepad](https://raw.githubusercontent.com/makepad/makepad/refs/heads/main/README.md)); revisão ([Console](https://console.dev/tools/makepad)); licença ([crates.io](https://crates.io/crates/makepad-widgets/0.6.0)); ausência no AccessKit ([accesskit.dev](https://accesskit.dev/)).

### 4.3 Slint

Como funciona: toolkit com DSL `.slint` que compila para código nativo, lógica em Rust, C++, JavaScript ou Python, renderizadores Skia, software ou WGPU ([Slint 1.17](https://slint.dev/blog/slint-1-17-released)).

Estado por alvo: desktop, mobile e embarcado como foco; Android e iOS com área segura e teclado virtual tratados nas releases 1.15 e 1.17 ([Slint 1.15](https://slint.dev/blog/slint-1-15-released), [Slint 1.17](https://slint.dev/blog/slint-1-17-released)). TV e D-pad sem suporte documentado encontrado [NÃO VERIFICADO]. Changelog mostra correções contínuas de Android e iOS em 2026 ([changelog Slint](https://github.com/slint-ui/slint/blob/master/CHANGELOG.md)).

Pontos fortes reais: acessibilidade em evolução com ações e propriedades acessíveis ([Slint 1.6](https://slint.dev/blog/slint-1-6-released)); live-preview e viewer remoto para mobile; binário nativo pequeno; releases frequentes.

Pontos fracos reais: licença. As opções são GPLv3, licença paga por assento com royalties por embarcado, ou licença royalty-free para desktop, mobile e web que exige widget AboutSlint ou selo público e proíbe embarcados e distribuição isolada ([royalty-free 2.0](https://slint.dev/agreements/slint-royalty-free-license.pdf), [licença 3.0.5](https://www.slint.dev/agreements/slint-software-license.pdf), [preços](https://slint.dev/pricing)). A regra do produto proíbe GPL/AGPL no binário, então o caminho gratuito impõe atribuição visível no produto e limitação de escopo; o caminho sem atribuição custa assentos e trava versão sem fallback perpétuo contínuo. DSL nova descarta tokens CSS e componentes do design. TV sem história pública.

Licença: incompatível com uso gratuito e invisível. Nota 1 em C7 e desclassificação prática, salvo decisão do dono de pagar e exibir atribuição, o que viola a direção de marca própria [NÃO VERIFICADO quanto a preço vigente].

Evidências: licenças e preços acima; acessibilidade ([blog 1.6](https://slint.dev/blog/slint-1-6-released)); mobile ([blog 1.15](https://slint.dev/blog/slint-1-15-released)).

### 4.4 Dioxus, inclui Dioxus Native e Blitz

Como funciona: framework Rust com modelo de componentes; renderizadores para web, desktop e mobile via WebView do sistema, liveview via websocket e caminho nativo experimental via Blitz com WGPU ([estrutura Dioxus](https://dioxuslabs.com/learn/0-7/beyond/project_structure)).

Estado por alvo: caminho mobile padrão é WebView, descrito como camada fina sobre o renderizador desktop ([estrutura Dioxus](https://dioxuslabs.com/learn/0-7/beyond/project_structure)). Nativo via Blitz em beta, com bugs e lacunas, utilizável por adotantes iniciais, sem recomendação de produção ([Blitz README](https://github.com/DioxusLabs/blitz/blob/main/README.md)). Integração Android do renderizador nativo tratada como experimental pela comunidade ([discussão Dioxus 5712](https://github.com/DioxusLabs/dioxus/discussions/5712)). iOS, tvOS e Android TV sem prova pública encontrada [NÃO VERIFICADO].

Pontos fortes reais: Rust único com HTML e CSS reaproveitáveis; Blitz promete GPU sem WebView; taffy de layout usado também por Zed e Bevy.

Pontos fracos reais: nativo imaturo; dois caminhos de renderização para sustentar; acessibilidade parcial; ecossistema menor que web; TV sem história.

Licença: MIT ou Apache-2.0 para Dioxus e Blitz [NÃO VERIFICADO em cartório, mas consistente com crates publicadas]. Sem veto.

Evidências: estrutura de renderizadores ([Dioxus](https://dioxuslabs.com/learn/0-7/beyond/project_structure)); beta do Blitz ([Blitz](https://github.com/DioxusLabs/blitz/blob/main/README.md)); Android nativo experimental ([discussão](https://github.com/DioxusLabs/dioxus/discussions/5712)).

### 4.5 Flutter, com Rust via FFI

Como funciona: UI em Dart com widgets próprios renderizados por engine gráfico; Rust entra como biblioteca dinâmica via C ABI, com `flutter_rust_bridge` gerando bindings, marshalling e async ([FFI Rust](https://www.rustfaq.org/en/how-to-use-rust-with-flutter-via-ffi/), [guia FFI](https://softwarepatternslexicon.com/rust/mobile-development-with-rust/cross-platform-development-with-rust-and-flutter)).

Estado por alvo: Android, iOS, desktop e web cobertos; Android TV com D-pad via FocusNode e pacotes como `dpad`, com manifesto Leanback ([dpad pub.dev](https://pub.dev/documentation/dpad/latest), [setup Android TV](https://github.com/nself-org/ntv/blob/main/flutter-archive/platforms/androidtv/SETUP.md)). tvOS da Apple sem suporte oficial pleno [NÃO VERIFICADO]. Integração de áudio nativo existente no ecossistema via FFI, como microfone ([microphone_flutter](https://pub.dev/packages/microphone_flutter)).

Pontos fortes reais: maturidade, hot reload, acessibilidade de widgets próprios e TV com prática pública; reutiliza lógica Rust para DSP, decode e cache.

Pontos fracos reais: dois runtimes permanentes, Dart e Rust, com fronteira FFI que impõe batching, cópias e disciplina de threads; binário maior com Flutter engine; design system em Dart, o que descarta CSS e tokens atuais; FFI atravessa áudio e biblioteca com custo de manutenção para uma pessoa; hi-fi exclusivo e bit-perfect continuam nativos fora do Dart.

Licença: Flutter sob BSD-3-Clause [NÃO VERIFICADO nesta pesquisa]; `flutter_rust_bridge` e crates Rust sob MIT ou Apache-2.0 conforme crates [NÃO VERIFICADO por item]. Sem veto conhecido, mas cada dependência precisa de auditoria antes de entrar.

Evidências: FFI e tamanho ([lexicon](https://softwarepatternslexicon.com/rust/mobile-development-with-rust/cross-platform-development-with-rust-and-flutter)); D-pad ([dpad](https://pub.dev/documentation/dpad/latest)); TV ([setup](https://github.com/nself-org/ntv/blob/main/flutter-archive/platforms/androidtv/SETUP.md)).

### 4.6 Compose Multiplatform

Como funciona: framework declarativo em Kotlin da JetBrains, baseado em Jetpack Compose, com compartilhamento de UI entre Android, iOS, desktop e web ([Compose Multiplatform](https://kotlinlang.org/compose-multiplatform)).

Estado por alvo: Android, iOS e desktop estáveis; web em beta; tvOS em beta no núcleo Kotlin ([estabilidade](https://kotlinlang.org/docs/multiplatform/supported-platforms.html)). TV Android com Compose tem `tv-material` 1.1.0 estável e guia oficial ([Compose TV](https://developer.android.com/training/tv/playback/compose)); tvOS com Compose exige fork comunitário com source set próprio, sem paridade de release ([fork tvOS](https://github.com/sajidalidev/compose-multiplatform-core)). Windows hi-fi com WASAPI exclusivo via Kotlin sem história no produto [NÃO VERIFICADO].

Pontos fortes reais: D-pad e foco de TV de primeira classe no Android; acessibilidade herdada da plataforma; releases paralelas estável e beta ([HysenLabs](https://hysenlabs.com/projects/jetbrains-compose-multiplatform)).

Pontos fracos reais: Kotlin, não Rust, o que duplica núcleo ou exige FFI para `talune-core`; tokens CSS descartados; tvOS fora do upstream; Windows vira alvo de segunda classe; time unitário assume toolchain Kotlin, Gradle e Xcode além de Rust.

Licença: Apache-2.0 ([HysenLabs](https://hysenlabs.com/projects/jetbrains-compose-multiplatform)). Compatível.

Evidências: estabilidade ([Kotlin](https://kotlinlang.org/docs/multiplatform/supported-platforms.html)); TV ([Android](https://developer.android.com/training/tv/playback/compose)); fork tvOS ([GitHub](https://github.com/sajidalidev/compose-multiplatform-core)).

### 4.7 Outros avaliados e cortados

Iced: GUI Rust inspirada em Elm, com renderizadores Vulkan, Metal, DX11 e DX12 e runtime web ([docs iced](https://docs.rs/iced/0-14-0/iced/)). Corte: sem mobile de fato, sem TV, sem leitor de tela consolidado e com aviso de software experimental na própria documentação.

egui com eframe: GUI imediata em Rust puro, MIT ou Apache-2.0, com AccessKit habilitado por padrão no eframe ([egui](https://github.com/emilk/egui), [lib.rs egui](https://lib.rs/crates/egui)). Corte: eframe declara Web, Linux, Mac, Windows e Android, sem iOS e sem TV; AccessKit cobre desktop e tem adaptadores móveis em evolução, sem prova de leitor de tela fim a fim no produto [NÃO VERIFICADO]; estética e navegação por D-pad fora do padrão de TV.

GPUI: framework GPU do Zed, híbrido imediato e retido ([docs GPUI](https://docs.rs/bezel-gpui/latest/gpui)). Corte: upstream desktop, iOS tratado como não planejado no issue oficial ([issue GPUI iOS](https://github.com/zed-industries/zed/issues/43206)); mobile só em forks comunitários em estágio inicial ([gpui-mobile](https://docs.rs/gpui-mobile/latest/gpui_mobile/)); acessibilidade via AccessKit em progresso, desabilitada no Zed em relatos públicos [NÃO VERIFICADO]; licença dividida entre GPUI Apache-2.0 e Zed GPL ([overview Zed](https://zed.dev/software-overview)).

Xilem e Masonry: arquitetura reativa sobre Masonry, com Vello, wgpu, Parley e AccessKit ([docs xilem](https://docs.rs/xilem/latest/xilem/)). Corte: alfa auto-declarado, backend Android não utilizável em geral e sem iOS ou TV ([docs masonry](https://docs.rs/masonry/latest/masonry/)).

## 5. Análise específica do Makepad

### 5.1 O que ele resolve melhor que WebView

Renderização própria em GPU elimina a fragmentação WebView2, WKWebView e System WebView, incluindo WebKitGTK no Linux. O mesmo código roda nos alvos sem baseline CSS por engine. TV deixa de ser WebView embarcada em Activity com foco brigando com o DOM: D-pad vira evento do framework, não key event disputado com WebView. Desempenho de lista longa e animação tende a GPU direta, sem custo de DOM, layout web e IPC por item visível. Binário evita Chromium e evita cauda longa de versão de System WebView em Android TV antiga.

### 5.2 O que ele não resolve

Acessibilidade: sem evidência de integração com leitor de tela, sem presença no ecossistema AccessKit e sem guia de teste com NVDA, VoiceOver, TalkBack e Orca [NÃO VERIFICADO por ausência, não por prova negativa]. Texto e IME: renderização própria de fonte exige refazer shaping, fallback, texto complexo, i18n e RTL, pontos classicamente caros e sem prova pública aqui [NÃO VERIFICADO]. Maturidade: branches rápidas, documentação de API considerada ausente por revisão independente e ecossistema pequeno. Ecossistema: sem equivalente a Media3, AVAudioSession, signing, updater e loja; áudio hi-fi continuaria fora, então a troca não remove `talune-audio`, só move o problema de UI. Risco de pessoa única: histórico centrado em poucos nomes públicos.

### 5.3 Custo de migração dado o `talune-client` atual

Base existente em 2026-11-05: scaffold Tauri 2 que compila e passa no gate; sete rotas como placeholders com tabela tipada e focus manager; tokens e fontes sincronizados com lock SHA-256; shell com 8 comandos sobre pipe real e fake atrás de variável de ambiente; composition root Windows `taluned-win` e root macOS in-process; CSP sem wildcard; testes de contrato de rota e tripwire de fronteira ([route talune-client](file://D:/Velora%20Audio/talune-client/docs/route.md)).

Migração para Makepad descartaria: rotas e `svelte-spa-router`; componentes Svelte; focus manager web; tokens CSS e `sync-tokens`; comandos Tauri e capabilities por janela; CSP e tripwire de WebView; testes Vitest de fronteira. Aproveitaria: `talune-core`, `talune-audio`, `talune-protocol`, `talune-dispatch`, especificação de métodos e fixtures, e o desenho de composition root, mas não o código do shell.

Estimativa honesta: reescrita da camada de apresentação inteira em DSL nova, sem reaproveitamento linha a linha, com acessibilidade e TV para reconstruir do zero e sem prova pública de leitor de tela. Para um time de uma pessoa após scaffold verde, custo maior que terminar as sete fatias de tela na stack atual. Por isso a seção 6 trata Makepad como reavaliação futura, não como híbrido agora: híbrido WebView mais Makepad duplicaria acessibilidade, foco e design sem remover nenhum risco atual.

## 6. Riscos de manter a stack atual e como os spikes S1 a S10 os mitigam

Manter não significa ignorar. Os riscos reais e o spike que mede cada um:

S1, toolchain MSVC: risco de build Windows travado em GNU. Mitigação: compilar release em MSVC e assinar; falha em S1 bloqueia Windows, não troca stack.

S2, WebView2 ausente ou antigo: risco de primeira execução sem engine. Mitigação: bootstrapper obrigatório ou corte de SO, conforme ADR 0001; medir taxa de fallback em piloto.

S3, sidecar em `Program Files`: risco de instalação, permissão e updater. Mitigação: instalar, desinstalar, atualizar e reverter com sidecar empacotado.

S4, IPC sob carga: risco de comando lento ou enfileirado entre UI e engine. Mitigação: medir latência por comando e posição a 1 a 4 Hz; falha isolada reescreve UI, não arquitetura.

S5, CoreAudio com WebView ocupado: risco de contenda de thread e prioridade de áudio no macOS. Mitigação: teste de 10 minutos com carga de UI e medição de dropout.

S6, lista de 5 mil itens: risco de scroll, virtualização e primeira pintura. Mitigação: benchmark com virtualização, medição de fps mediano e latência de input; gatilho numérico na seção 7.

S7, zero segredo no WebView: risco de vazamento de token, JWT, `device_code` ou URL assinada. Mitigação: tripwire automatizado mais revisão de DTO; falha é bloqueante de release, não de stack.

S8, D-pad e foco em TV: risco de controle inalcançável sem mouse. Mitigação: matriz de navegação por D-pad em Android TV real; falha tira TV do 0.1 por decisão explícita, não troca stack sozinha.

S9, Media3 em background: risco de morte de serviço e perda de sessão no Android. Mitigação: teste de background com tela desligada e troca de rede.

S10, `AVAudioSession` e Now Playing: risco de interrupção, rota e centro de controle no iOS. Mitigação: teste de chamada, Siri, fone e troca de saída.

Riscos de trocar agora: reescrever UI sem prova de acessibilidade; assumir DSL ou FFI permanente; perder capabilities, CSP, updater e plugins móveis do Tauri; dividir teste em duas stacks; adiar as sete fatias de tela por meses. Nenhum spike atual autoriza esse custo.

## 7. Gatilhos objetivos para reabrir a decisão

Qualquer gatilho abaixo abre ADR novo. Nenhum deles, sozinho, escolhe a substituta; a seção 8 define como comparar.

G1, lista S6: reabrir se, após virtualização e uma iteração de otimização, lista de 5 mil itens ficar abaixo de 55 fps medianos em scroll contínuo de 10 segundos, ou latência de input acima de 100 ms, ou primeira pintura acima de 1.500 ms em aparelho Android TV de referência do piloto, medido em release.

G2, D-pad em TV: reabrir se qualquer controle visível em qualquer rota ficar inalcançável por D-pad, ou se foco se perder sem rota de recuperação, após uma iteração de correção de foco e ordem de tabulação.

G3, WebView em Android TV: reabrir se System WebView abaixo do baseline declarado falhar em mais de 5 por cento da base instalada do piloto, sem caminho de bootstrapper ou atualização.

G4, IPC S4: reabrir se latência comando-resposta p95 acima de 250 ms sob carga de posição a 4 Hz, após uma iteração de protocolo e batching.

G5, acessibilidade: reabrir se leitor de tela em qualquer alvo não anunciar nome, papel e estado dos controles críticos de playback e fila após correção de ARIA, ou se contraste 4.5:1 for inalcançável sem tema separado.

G6, empacotamento mobile: reabrir se assinatura, instalação em loja ou updater não passar em Android, iOS ou TV após duas tentativas com toolchain suportada.

G7, abandono ou licença: reabrir se Tauri 2 ficar sem release de segurança por mais de 180 dias, ou se mudança de licença introduzir copyleft ou atribuição obrigatória no binário.

Medir antes de concluir: cada gatilho exige aparelho real, build release, roteiro de teste arquivado e números anexados ao ADR novo.

## 8. Experimento mínimo recomendado

Sem gatilho disparado, nenhum experimento agora. Terminar as sete fatias de tela rende mais que benchmarking prematuro.

Se G1, G2 ou G3 disparar, rodar um spike por candidata, com teto de 1 dia cada, nesta ordem: Makepad primeiro, Slint depois, Flutter por último. Dioxus, Compose, Iced, egui, GPUI e Xilem não entram no spike: motivos de corte na seção 3.

Escopo fixo do spike: tela de biblioteca com 5 mil itens virtuais, player bar com play, pause, next e posição, navegação por D-pad em Android TV real e varredura de leitor de tela em desktop. Proibido tocar `talune-core`, `talune-audio` e `talune-protocol`; dados via fake local.

Critério de aceite único: passar em todos os itens, sem exceção parcial. Lista com 55 fps medianos ou mais em 10 segundos, input até 100 ms, primeira pintura até 1.500 ms; todos os controles alcançáveis por D-pad com foco sempre visível; leitor de tela anunciando nome, papel e estado dos controles críticos; licença compatível sem atribuição visível e sem copyleft; tokens do `talune-design` aplicáveis sem fork de marca. Falhou um item, a candidata está fora. Passou tudo, o dono decide com números na mesa.

## 9. Decisões que só o dono do produto toma, cada uma com recomendação

Trocar a stack de UI: só o dono. Recomendação: não trocar; reabrir somente por gatilho da seção 7.

Declarar 1.0.0 ou subir MAJOR: só o dono. Recomendação: manter 0.x até o 0.1 do produto e duas minors sem quebra, conforme versionamento vigente.

Criar, mover ou apagar tag publicada: só o dono. Recomendação: nunca reescrever tag; divergência vira nota histórica, não reescrita.

Cortar Android TV do 0.1 por S8, S9 ou WebView: só o dono, por decisão explícita. Recomendação: cortar alvo em vez de trocar stack se falha for isolada à TV.

Pagar licença Slint ou aceitar atribuição visível: só o dono. Recomendação: não pagar e não exibir atribuição de toolkit no produto; manter veto a GPL e atribuição.

Migrar toolchain Windows para MSVC antes de UI nova: decisão de ambiente com dono. Recomendação: decidir antes da fase de fatias, pois bloqueia build Windows.

Mudar fronteira de segredo ou afrouxar CSP e capabilities: só o dono, com revisão de segurança. Recomendação: nunca afrouxar; falha em S7 bloqueia release.

Adotar híbrido WebView mais nativo: só o dono. Recomendação: não hibridizar; duas stacks duplicam acessibilidade e foco sem remover risco.

## 10. Fontes

Acesso em 2026-11-05 para todos os itens, salvo data explícita no título.

Makepad e Rust nativo: README oficial com alvos, toolchain `cargo makepad` e DSL ao vivo ([README](https://raw.githubusercontent.com/makepad/makepad/refs/heads/main/README.md)); revisão com tvOS, iOS e ressalva de widgets não nativos ([Console](https://console.dev/tools/makepad)); licença MIT ou Apache-2.0 ([makepad-widgets](https://crates.io/crates/makepad-widgets/0.6.0)); plataforma 1.0.0 ([lib.rs](https://lib.rs/crates/makepad-platform)).

Tauri: núcleo 2.12.3 e correções Android e iOS ([releases](https://v2.tauri.app/release/tauri)); anúncio 2.12 com MSRV 1.90 ([blog](https://v2.tauri.app/blog/tauri-2.12)); Tauri 2.0 com mobile ([Tauri 2.0](https://v2.tauri.app/)); TV via manifesto Leanback ([issue 10534](https://github.com/tauri-apps/tauri/issues/10534)); trajetória mobile beta a GA como estimativa de terceiros [NÃO VERIFICADO] ([roadmap](https://federicocalo.dev/en/blog/tauri-mobile-android-ios)); tamanhos contra Electron ([comparativo](https://devtoolpicks.com/blog/tauri-vs-electron-indie-hackers-2026)).

Svelte: runes, bundle pequeno e sem DOM virtual ([guia 2026](https://dev.to/stacknotice/svelte-5-complete-guide-2026-5eb8)).

Slint: licença paga 3.0.5 ([licença](https://www.slint.dev/agreements/slint-software-license.pdf)); licença royalty-free 2.0 com atribuição e exclusão de embarcados ([royalty-free](https://slint.dev/agreements/slint-royalty-free-license.pdf)); preços e assentos ([preços](https://slint.dev/pricing)); acessibilidade ([blog 1.6](https://slint.dev/blog/slint-1-6-released)); Android e iOS com área segura e teclado ([blog 1.15](https://slint.dev/blog/slint-1-15-released)); release 1.17 ([blog](https://slint.dev/blog/slint-1.17-released)); changelog ([GitHub](https://github.com/slint-ui/slint/blob/master/CHANGELOG.md)); TV e D-pad sem fonte oficial encontrada [NÃO VERIFICADO].

Dioxus: estrutura de renderizadores com mobile via WebView ([docs](https://dioxuslabs.com/learn/0-7/beyond/project_structure)); Blitz em beta ([README](https://github.com/DioxusLabs/blitz/blob/main/README.md)); Android nativo experimental ([discussão 5712](https://github.com/DioxusLabs/dioxus/discussions/5712)).

Flutter: FFI, marshalling, threads e tamanho ([lexicon](https://softwarepatternslexicon.com/rust/mobile-development-with-rust/cross-platform-development-with-rust-and-flutter)); FFI mínimo ([Rust FAQ](https://www.rustfaq.org/en/how-to-use-rust-with-flutter-via-ffi/)); D-pad ([dpad](https://pub.dev/documentation/dpad/latest)); setup Android TV ([ntv](https://github.com/nself-org/ntv/blob/main/flutter-archive/platforms/androidtv/SETUP.md)); licença BSD-3-Clause [NÃO VERIFICADO].

Compose: produto ([página](https://kotlinlang.org/compose-multiplatform)); estabilidade com tvOS em beta ([Kotlin](https://kotlinlang.org/docs/multiplatform/supported-platforms.html)); TV com `tv-material` ([Android](https://developer.android.com/training/tv/playback/compose)); fork tvOS comunitário ([GitHub](https://github.com/sajidalidev/compose-multiplatform-core)); releases paralelas ([HysenLabs](https://hysenlabs.com/projects/jetbrains-compose-multiplatform)).

Stacks cortados: Iced experimental e sem mobile ([FAQ](https://jl710.github.io/iced-guide/faq.html), [docs](https://docs.rs/iced/0-14-0/iced/)); egui com Android e sem iOS ou TV ([GitHub](https://github.com/emilk/egui)); GPUI com licença dividida ([Zed](https://zed.dev/software-overview)) e iOS não planejado ([issue](https://github.com/zed-industries/zed/issues/43206)); GPUI mobile só em fork inicial ([docs](https://docs.rs/gpui-mobile/latest/gpui_mobile/)); Xilem em alfa ([docs](https://docs.rs/xilem/latest/xilem/)) com Android não utilizável em geral ([masonry](https://docs.rs/masonry/latest/masonry/)).

Acessibilidade e TV: AccessKit com integrados listados sem Makepad ([site](https://accesskit.dev/)); navegação por D-pad ([Android](https://developer.android.com/training/tv/start/navigation)); controles de TV ([Android](https://developer.android.com/training/tv/start/controllers)); TalkBack em TV ([suporte](https://support.google.com/androidtv/answer/6123320?hl=en)).

Produto: ADR 0001 vigente (`docs/adr/0001-tauri-svelte-client-stack.md`); topologia (`docs/adr/0002-repository-topology-core-audio-client.md`); versões (`docs/adr/0003-wire-and-artifact-versioning.md`); despacho (`docs/adr/0004-domain-dispatch-and-composition-root.md`); rota do cliente (`talune-client/docs/route.md`); metas e spikes S1 a S10 (`GOALS.md`).
