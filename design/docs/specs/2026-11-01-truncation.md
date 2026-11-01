# Truncamento: sidebar e player bar

Data: 2026-11-01. Branch: `feat/ui-port`. Repositório: `talune-design`.

> **Status: planejado, não implementado.** Esta spec só desenha o contrato.
> Nenhum código muda por causa dela. Vale para Windows e macOS; o Windows
> (WinUI 3 via `windows-reactor`) é canônico e o macOS segue o mesmo mapa.

## 1. Problema e impacto

Dois textos do produto truncam hoje: a sidebar corta "Salvar para depois"
e a player bar corta "Nada tocando". O primeiro esconde uma aba da
Coleção; o segundo é o estado vazio mais visto do app. Nos dois, o corte
acontece sem tooltip, sem largura mínima e sem prioridade definida — o
usuário não tem como ler o texto completo. Impacto: navegação e estado de
reprodução ilegíveis; leitor de tela sem texto alternativo completo.

## 2. Evidência

App Windows (efeito visível):

- `app/src/sidebar.rs:44`: rótulo "Salvar para depois".
- `app/src/shell.rs:315-384`: `collection_tab_item` monta `TextBlock`
  com o título sem `text_trimming`, sem `text_wrapping` e sem `max_width`,
  numa coluna `STAR` dividida com ícone, selo e selo `WIP`.
- `app/src/shell.rs:549-645`: `rail_button` com o mesmo padrão de rótulo
  sem corte declarado (`:556-566`).
- `app/src/shell.rs:746-978`: player bar em 3 zonas; `:792-816` o bloco
  esquerdo usa `CharacterEllipsis` (`:808`, `:813`) sem largura mínima e
  sem tooltip próprio (o botão tem `tooltip` fixo "Abrir Tocando agora").
- `app/src/shell.rs:783`: estado vazio "Nada tocando".
- `app/src/shell.rs:489-500`: `playlist_row` com ellipsis nas duas linhas.
- `app/src/components.rs:176-186` (`track_row`) e `:246-259`
  (`track_line`): ellipsis declarada; sidebar e rail não declaram.

Kit (medidas e lacunas):

- `docs/kit/components/sidebar-item.md:10-17`: linha `size.sidebarRow`
  40, ícone 20/24, botão colapsado 40 — sem regra de ellipsis, tooltip ou
  prioridade entre ícone, rótulo e selo.
- `docs/kit/components/player-bar.md:12-23`: esquerda flexível, capa 52,
  seek com clamp 120–704 — sem largura mínima da zona de texto nem regra
  para o estado vazio.
- `docs/kit/components/rail.md:10-16`: rail 240 expandido, 72 colapsado.
- `docs/kit/layout-desktop.md:26-52`: rail, coleção com 9 itens e linha
  de playlist 52; `:104-115` player bar com esquerda flexível.
- `docs/kit/typography.md:28-42`: estilos e papéis; `:57` "Não corte texto
  essencial: use quebra ou elipse com tooltip".
- `docs/kit/adapt.md:18-27`: Windows e macOS só divergem em altura de
  controle (32/28), anel de foco (2/3) e atalhos; truncamento é idêntico.
- `docs/kit/port-contract.md:16-20`: shell Windows/macOS com rail
  240/72 e player bar 88/capa 52.
- Tokens: `size.rail` 240, `size.railCollapsed` 72, `size.playerBar` 88,
  `size.sidebarRow` 40 (`tokens/talune.tokens.json:196-228`).

Plataforma:

- `windows-rs/crates/tools/reactor/src/schema.toml:186`: `TextTrimming`.
- `windows-rs/crates/tools/reactor/bindings.txt:330`:
  `Microsoft::UI::Xaml::TextTrimming`.
- `windows-rs/crates/tests/libs/reactor/src/smoke.rs:209`: tooltip com
  texto declarado (forma canônica de nome acessível + dica).

## 3. Opções e decisão recomendada

| Opção | Ideia | Custo |
| --- | --- | --- |
| A. Ellipsis + tooltip em tudo | Corte com texto completo no hover/foco | Barato; não resolve falta de espaço real |
| B. Largura mínima + ellipsis + tooltip | Zona de texto nunca esmaga; corta com elegância | Exige medir rail 240/72 e player 88 |
| C. Quebra em duas linhas | "Salvar / para depois" | Quebra ritmo da rail de 40; player bar de 88 não comporta |
| D. Abreviar rótulos | "Salvar depois" | Muda o produto; pt-BR perde clareza |

Decisão recomendada: **B, com A como piso**. Todo rótulo de navegação e
da player bar tem ellipsis declarada + tooltip com o texto completo +
nome acessível completo. A zona de texto tem largura mínima; abaixo dela,
o layout colapsa (rail) ou comprime o centro (player) em vez de esmagar o
texto. Quebra de linha e abreviação ficam proibidas nestes dois
componentes.

## 4. Contrato, schema e medidas propostos

Muda o kit (`sidebar-item.md`, `player-bar.md`) e os dois componentes.
Nada muda em token: medidas saem do `size` vigente.

Sidebar (`sidebar-item.md` + `rail.md`):

- Linha 40 (`size.sidebarRow`), ícone 20, vão 10 (vigente).
- Rótulo: ellipsis no fim (`CharacterEllipsis`/equivalente nativo),
  1 linha, sem quebra; tooltip = título completo; `automation_name` =
  título completo (já existe no app, manter).
- Prioridade de espaço na linha: ícone > rótulo > selo `WIP`. Selo nunca
  empurra o rótulo para zero: largura mínima do rótulo 64 na rail 240.
- Rail 240: "Salvar para depois" (17 caracteres) cabe em `bodySmall`
  14/20 com a conta 240 − padding 24 − ícone 36 − vão 20 − selo; se o selo
  `WIP` sair um dia, o espaço volta ao rótulo, sem reespecificar.
- Rail 72: só ícone 24, rótulo some; tooltip + nome acessível obrigatórios
  (comportamento vigente, vira contrato).

Player bar (`player-bar.md`):

- Esquerda flexível com largura mínima 160 (capa 52 + vão 12 + texto 96);
  abaixo disso, o centro encolhe primeiro (seek tem clamp 120–704).
- Título em `body`, artista em `bodySmall`, 1 linha cada, ellipsis no fim.
- Estado vazio: "Nada tocando" + "Selecione uma faixa" com a mesma regra;
  nunca corta sem tooltip.
- Tooltip do bloco = `"{título}, {artista}"`; nome acessível do botão
  mantém o formato vigente "Tocando agora: …".
- Janela compacta (< 1180 no app): centro 300, direita 262 — o mínimo da
  esquerda continua valendo; o corte, se houver, é no centro, não no
  título da faixa.

Nomes longos (faixas, playlists, artistas): mesma regra — ellipsis +
tooltip + nome acessível. `caption` 12 é o piso; nada abaixo disso.

## 5. UI e comportamento esperado

- Sidebar expandida: todos os 9 itens da Coleção legíveis, incluindo
  "Salvar para depois"; selo `WIP` visível sem comer o rótulo.
- Sidebar colapsada: ícones com tooltip no hover **e** no foco.
- Player bar: faixa atual legível até o mínimo; estado vazio legível;
  seek e transporte nunca invadem a zona de texto.
- Foco de teclado mostra o tooltip (paridade com hover); leitor de tela
  anuncia o texto completo pelo nome acessível, não pelo texto cortado.
- Reduced motion: sem mudança (corte é estático, sem animação).

## 6. Testes e roteiro visual

- Teste de unidade (app): cada `TextBlock` de rótulo declara ellipsis de
  fim; cada controle tem tooltip e nome acessível iguais ao texto
  completo (incluir "Salvar para depois" e "Nada tocando" como casos).
- Teste de layout: rail 240 com selo `WIP` não corta rótulo de 17+
  caracteres; rail 72 esconde rótulo e mantém tooltip; player bar em 960
  (mínima) mantém esquerda ≥ 160.
- Roteiro visual manual: janela 960×640 e 1440; rail expandida/colapsada;
  faixa com título de 80 caracteres; estado vazio; zoom de texto do
  Windows em 125% (títulos podem parar em 200%, corpo escala —
  `typography.md:59`).
- Matriz Windows/macOS: mesma spec; macOS confere altura de controle 28
  e anel 3, sem divergir no corte. iOS/Android fora desta spec.

## 7. Rollout, fases e riscos

- Fase 1 (kit): escrever as regras em `sidebar-item.md` e
  `player-bar.md`; sem código.
- Fase 2 (Windows): aplicar ellipsis/tooltip/mínimos no app; testes de
  unidade + roteiro visual.
- Fase 3 (macOS): seguir o mapa quando o port existir.
- Riscos: tooltip do WinUI some rápido (forma do smoke cobre texto
  declarado; validar duração); zoom 125%+ pode exigir mínimo maior que
  160 (medir, não chutar); selo `WIP` temporário não vira medida fixa.

## 8. Decisões em aberto

1. Tooltip com delay próprio? Recomendação: não; usar o nativo da
   plataforma nas duas.
2. Largura mínima 160 da zona esquerda é final? Recomendação: piso para
   a spec; validar em 960 com zoom 125% e ajustar com medida, não palpite.
3. Marquee (rolagem) no título da player bar? Recomendação: não; viola
   reduced motion e o kit não prevê.
4. Abreviar "Salvar para depois"? Recomendação: não; o produto fala
   pt-BR completo e a rail 240 comporta.
