# 13 — Roadmap de implementação

Data: 2026-11-01. Base: `12-talune-mapping.md` e `blueprint.json`.
Esta versão substitui o roadmap anterior, escrito quando o app Windows ainda era
um casco. A ordem abaixo parte do código atual: fundação, catálogo e reprodução
já existem no Windows; o que falta é acabamento, mutações e sistema.

## Princípio

**Primeiro o dado, depois a tela.** Nenhuma tela nova começa por pixel de um
método que não existe no protocolo. Exceção: componentes reutilizáveis podem
nascer antes, desde que recebam dado por parâmetro e não inventem conteúdo.

Para o Swift, a regra é mais dura: **portado não é pronto**. Uma tela Swift só
conta quando `swift build`, `swift test` e execução no macOS passam, com serviço
real ligado por FFI. Hoje nenhuma das três coisas aconteceu.

## Estado em 2026-11-01

| Fase | Tema | Estado | O que já existe | O que falta |
|---|---|---|---|---|
| 1 | Fundação | Concluída no Windows | Cliente do engine, sessão, login external/device, rotas tipadas, settings básicos, estados de conexão | Persistência de settings, toasts, erro global |
| 2 | Catálogo e biblioteca | Quase concluída | Home (Para você), busca completa, detalhe de álbum/playlist/artista, biblioteca de 5 abas | Explore, menus/diálogos, mix/rádio/perfil, abas profundas, compras/salvar depois |
| 3 | Reprodução | Quase concluída | Player bar, fila, now playing, qualidade, dispositivos, seek, shuffle/repeat | Volume editável, letras, créditos, downloads/offline |
| 4 | Paridade fina | Não iniciada | Nada além do esqueleto de settings | Settings completos, EQ, visualizador, fundo, compacto, tray, uploads |
| 5 | Swift | Em código | Shell, home, busca, biblioteca, detalhe, fila, now playing, player, login, settings, qualidade | Compilar, FFI, testes, paridade de superfície |

Contagem: Windows **8 prontas, 3 parciais, 5 WIP, 8 faltando**. Swift
**7 portadas, 6 parciais, 3 WIP, 8 faltando; 0 compiladas**.

## Ordem revista

| Onda | Tema | Por que agora | Depende de |
|---|---|---|---|
| 1 | Fechar reprodução | O engine já toca, enfileira e responde letras; falta a UI e o volume | Fila e player atuais |
| 2 | Fechar navegação | Biblioteca e detalhe existem, mas não são operáveis sem menus e mutações | Protocolo de mutações |
| 3 | Paridade de sistema | Settings, tray, compacto e fundo fecham o uso diário | Onda 1 e 2 |
| 4 | Catálogo editorial | Explore, mix, rádio e perfil exigem core novo | Modelo de shelves |
| 5 | Swift | Só faz sentido depois que o contrato estabilizar | FFI e build macOS |
| 6 | Extras | EQ, visualizador e uploads são caros e adiáveis | DSP e API de upload |

---

## Onda 1 — Fechar reprodução

**Objetivo:** nenhum controle do player fica inerte. Letras e créditos deixam
de ser placeholder.

| # | Tarefa | Camada | Depende de | Pronto quando |
|---|---|---|---|---|
| 1.1 | `volume.set` e mute no engine | Engine + protocolo | Core | Slider do player altera o volume; mute alterna; erro tipado |
| 1.2 | Volume editável na player bar | UI | 1.1 | Percentual muda, persiste na sessão e não usa `Noop` |
| 1.3 | Letras: painel e fullscreen | UI | `lyrics` e posição | Linha ativa acompanha; scroll manual desliga follow; estados loading/erro/offline |
| 1.4 | Créditos reais de faixa e álbum | Protocolo + core + UI | Modelo de créditos | Aba mostra função e pessoa; sem dado, mostra vazio honesto |
| 1.5 | Fila página com histórico | UI | `queue.*` | Aba Fila e Recentes; limpar, remover e tocar posição |
| 1.6 | Capa real no now playing e na player bar | UI | URL de imagem no playback | Capa acompanha a faixa; placeholder só quando não há arte |
| 1.7 | Downloads e modo offline | Core + protocolo + UI | Fila de download | Baixar álbum, tocar offline, banner e retry |

**Critério de pronto:** play, pause, seek, next, previous, volume, mute, fila,
letras e créditos refletem o engine. Nenhum botão visível é `Noop`.

**Fora de escopo:** EQ, visualizador, uploads.

---

## Onda 2 — Fechar navegação

**Objetivo:** biblioteca e detalhe viram ferramentas de uso diário, não só
listas.

| # | Tarefa | Camada | Depende de | Pronto quando |
|---|---|---|---|---|
| 2.1 | Menus de contexto por entidade | UI + protocolo | Mutações | Faixa, álbum, playlist e artista têm menu com tocar, fila, like, ir para e share |
| 2.2 | Criar, editar e excluir playlist | Protocolo + engine + UI | Mutações no wire | Diálogo confirma; lista atualiza sem reload manual |
| 2.3 | Adicionar/remover faixa e salvar item | Protocolo + engine + UI | Mutações | Like, salvar álbum e salvar para depois persistem |
| 2.4 | Toasts com ação | UI | 2.1–2.3 | Erro e sucesso aparecem; ação desfaz ou abre item; pilha limita a 3 |
| 2.5 | Diálogos restantes | UI | 2.2 | Confirmar exclusão, atalhos, bio e organizar upload |
| 2.6 | Biblioteca plena | UI + engine | Listagens | Mixes, vídeos, compras, salvar depois, downloads e uploads |
| 2.7 | Paginação e sort persistente | UI + engine | `library.query` | “Carregar mais” funciona; sort sobrevive ao restart |
| 2.8 | Mix, rádio e perfil | Core + protocolo + UI | Modelo de catálogo | Cada tipo abre, toca e salva |
| 2.9 | Feed: Editores e Uploads | Core + UI | Modelo de feed | Abas deixam de ser WIP ou somem do produto |

**Critério de pronto:** criar playlist, adicionar faixa, remover, favoritar e
desfazer funcionam sem placeholder. Toda aba tem vazio, erro e retry.

**Dependência crítica:** 2.1–2.5 exigem mutações no protocolo. Sem elas, a UI
fica decorativa. Se o wire atrasar, entregar 2.2 e 2.3 antes de 2.1.

---

## Onda 3 — Paridade de sistema

**Objetivo:** o app se comporta como aplicativo de desktop, não como página.

| # | Tarefa | Camada | Depende de | Pronto quando |
|---|---|---|---|---|
| 3.1 | Settings completos | UI + protocolo + engine | `settings.get/set` | Todo controle lê e grava; busca de settings funciona; 50 registros mapeados |
| 3.2 | Persistência de tema, qualidade, volume e rota | Engine + UI | 3.1 | Reiniciar restaura o estado |
| 3.3 | Tray, media keys, SMTC e single instance | UI + engine | Player | Fechar para tray mantém áudio; teclas controlam; segunda instância entrega para a primeira |
| 3.4 | Modo compacto | UI | Player | 320×320, always-on-top, geometria lembrada |
| 3.5 | Fundo do player | UI | Player | Blur/Color, scrim e picker; troca sem flicker |
| 3.6 | Link handler `tidal://` | UI + engine | 3.3 | Link abre item na instância existente |
| 3.7 | Offline global | UI | 1.7 | Banner e blank aparecem em qualquer rota; modo offline desliga rede |

**Critério de pronto:** instalar, fechar para tray, controlar por teclado de
mídia, reabrir e encontrar tudo como deixou.

---

## Onda 4 — Catálogo editorial

**Objetivo:** sair da Home única e cobrir a entrada do produto TIDAL.

| # | Tarefa | Camada | Depende de | Pronto quando |
|---|---|---|---|---|
| 4.1 | Modelo de shelf no core | Core | Nenhuma | Shelf tem id, título, itens, cursor e tipo |
| 4.2 | Explore: gêneros, humores, décadas | Core + protocolo | 4.1 | Pill abre página de dados |
| 4.3 | Página de módulo e “Ver tudo” | UI | 4.1, 4.2 | Grade/tabela carrega mais sem perder posição |
| 4.4 | Home: Editores e Uploads | Core + UI | 4.1 | Abas com dado real ou removidas |

**Critério de pronto:** Home → Explore → módulo → álbum funciona sem
placeholder. Se o core não tiver shelf, esta onda fica para depois da 5.

---

## Onda 5 — Swift

**Objetivo:** transformar o port em app executável.

| # | Tarefa | Camada | Depende de | Pronto quando |
|---|---|---|---|---|
| 5.1 | `swift build` no macOS | Build | Xcode | Compila sem erro |
| 5.2 | `swift test` no `shared/` e `macos/` | Testes | 5.1 | Suíte passa |
| 5.3 | FFI UniFFI sobre core/protocolo | FFI | Contrato estável | Serviço real substitui `UnavailableTaluneService` |
| 5.4 | Transporte e sessão no `AppModel` | Swift | 5.3 | Login, catálogo, fila e playback reais |
| 5.5 | Paridade de telas | Swift | 5.4 | Shell, home, busca, biblioteca, detalhe, fila, now playing e player iguais ao Windows |
| 5.6 | Paridade de sistema no macOS | Swift | 5.5 | Tray, menu, atalhos e background |
| 5.7 | App iOS | Swift | 5.4 | Mini player, fila e now playing em tela cheia |

**Critério de pronto:** app macOS abre, autentica, busca, toca e enfileira com o
mesmo contrato do Windows. Sem isso, o port continua sendo código, não produto.

**Risco:** o port foi revisado por inspeção. O primeiro build pode expor erro de
tipo, import ou disponibilidade de API. Orçar esse ciclo antes de prometer data.

---

## Onda 6 — Extras caros

**Objetivo:** paridade visual e recursos distintivos. Podem sair do release.

| # | Tarefa | Camada | Depende de | Pronto quando |
|---|---|---|---|---|
| 6.1 | EQ gráfico e paramétrico | Core + UI | DSP | Curva audível; preset salva; bit-perfect faz bypass |
| 6.2 | APO, AutoEQ e crossfeed | Core + UI | 6.1 | Importa/exporta e aplica por device |
| 6.3 | Visualizador via plugin | UI + engine | Audio tap | Plugin desenha barras sem travar a UI |
| 6.4 | Uploads | Core + protocolo + UI | API de upload | Grade, organizar, editar e excluir |
| 6.5 | Compras e salvar para depois | Core + UI | Listagens | Abas listam e abrem item |
| 6.6 | TTFS na UI | UI | Métrica no status | Primeiro som aparece no painel de qualidade |
| 6.7 | Acessibilidade, i18n e teclado | UI | Ondas 1–3 | Navegação por teclado, foco visível e leitor de tela |

**Critério de pronto:** EQ altera o som e sobrevive ao restart; upload completo
aparece na grade; visualizador não derruba frames.

---

## Ordem de corte

Se o tempo apertar, corte nesta ordem:

1. Visualizador.
2. Uploads.
3. EQ.
4. Compras e salvar para depois.
5. Explore editorial.
6. Créditos.
7. Tray/media keys.
8. Swift.

Não corte: volume, letras, menus/diálogos/toasts, biblioteca plena, downloads e
persistência. Sem esses, o produto não é um cliente de música completo.

O Swift é exceção à regra: se o objetivo for Windows primeiro, ele sai do
release sem culpa. Se o objetivo for macOS, ele é a fase 1, não a 5.

## Critério de pronto global

Uma pessoa consegue, em uma máquina limpa:

1. Instalar, abrir e entrar na conta.
2. Ver Home com dados reais.
3. Buscar, abrir álbum e tocar.
4. Enfileirar, reordenar, pular e buscar posição.
5. Controlar volume e mute.
6. Ver letras e créditos.
7. Salvar álbum, criar playlist e adicionar faixa.
8. Baixar e ouvir offline.
9. Trocar dispositivo e ver bit-perfect/fallback.
10. Fechar para tray e continuar ouvindo.
11. Reabrir e encontrar tudo como deixou.

Se qualquer passo depender de placeholder, a onda correspondente não está
pronta.
