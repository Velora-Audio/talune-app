# Materiais nativos da janela (Mica + Liquid Glass público)

Data: 2026-11-07. Branch de implementação: `feat/blur-player-windows`.
Decisão: `docs/adr/0002-efeitos-nativos-de-janela.md`.
Design: `talune-design/docs/specs/2026-11-07-atmosfera-janela.md`.

## Premissas

1. `tauri` continua 2.12.5 (versões fixadas; upgrade lê changelog e docs.rs).
2. Só a janela `main`; nenhuma janela nova nesta fatia.
3. Identidade escura única (`"theme": "Dark"`, `color-scheme: dark`).
4. Nenhuma API privada em código de produto (sem `useSystemAppearance`).
5. Há onde validar: Windows 11 com WebView2 evergreen e um Mac real.

## 1. Objetivo

Trocar o fundo sólido da janela pelo material nativo de cada SO — Mica no
Windows 11, Liquid Glass público no macOS 26+ — mantendo o player, o
contraste e os fallbacks exatamente como estão. A UI não muda um pixel de
layout: o fundo do documento e a barra de título abraçam o material do
sistema quando o shell confirma; o restante do player (barra e pill)
segue sólido, sem blur nem tinte.

## 2. Escopo

Entra:

- `"transparent": true` na janela `main` do `src-tauri/tauri.conf.json`;
- `set_effects` no `setup` de `src-tauri/src/lib.rs`, ao lado do
  `set_decorations(false)`: `Effect::MicaDark` sob `#[cfg(windows)]`,
  `Effect::LiquidGlassRegular` sob `#[cfg(target_os = "macos")]` com guarda
  de versão (26+; abaixo disso, sem efeito);
- erro de `set_effects` em `eprintln!` com a janela seguindo sólida;
- auditoria dos fundos raiz do CSS (base opaca garantida, translúcido só no
  player);
- revalidação de contraste com captura sobre o material real.

Não entra:

- comando Tauri novo, capability nova ou DTO novo (efeito decidido no Rust);
- `-apple-visual-effect` ou qualquer pref privado;
- `Acrylic`, `Tabbed` ou material clássico do macOS sem spike em Mac real;
- mudança de layout, de token ou do CSS do player;
- Snap Layouts, semáforos redesenhados, About/Quit (pendências existentes);
- mobile e Linux (valem CSS + sólido).

## 3. Mapa por plataforma

| Alvo | Janela | Player (barra e pill) | Fallback |
| --- | --- | --- | --- |
| Windows 11 (sistema em dark) | `MicaDark` via DWM | sólidos (degrau do acrílico suspenso) | sólido da Develop |
| macOS 26+ | `LiquidGlassRegular` | sólidos | sólido atual |
| macOS < 26 | sólida (sem efeito) | sólidos | sólido atual |
| iOS / Android / TV | nativa, sem efeito | sólidos | sólido |
| Navegador (`localhost`) | n/a | sólidos | sólido |

`MicaDark` (não `Mica`): produto dark-only; o material exige o sistema em modo escuro — validar sempre com o Windows em dark.
`LiquidGlassRegular` (não `Clear`) porque o claro vaza texto.

## 4. Implementação

### 4.1 `tauri.conf.json`

```json
{
  "label": "main",
  "transparent": true
}
```

Só a janela `main`. `theme: Dark`, `visible: false` no nascimento e o
`window-state` continuam como estão.

### 4.2 `src-tauri/src/lib.rs` (no `setup`, onde a janela já é obtida)

```rust
#[cfg(windows)]
if let Err(error) = janela.set_effects(
    tauri::window::EffectsBuilder::new()
        .effect(tauri::window::Effect::MicaDark)
        .build(),
) {
    eprintln!("talune-client: set_effects: {error}");
}
```

macOS equivalente sob `#[cfg(target_os = "macos")]`, com a guarda de versão
antes (só aplica em 26+; abaixo, pula em silêncio). Nenhum `allow-*` novo:
chamada Rust-para-Rust, fora do IPC.

O shell guarda o material confirmado em estado gerenciado
(`MaterialAplicado`) e entrega via campo `material` no comando existente
`client_info`; a UI reflete em `document.documentElement.dataset` no boot
(`plataforma.carregar()`), quando o documento já existe — sem corrida, sem
comando novo, sem capability nova. A janela segue com o material oficial
do SO; no player, nada de acrílico neste estado — o fundo do documento e a
barra de título abraçam o material, e as barras sólidas do token cobrem o
resto.

### 4.3 Auditoria de fundos (antes de ligar)

- Raiz sólida por padrão (`body` com `background` do token); abrem para o
  material **o fundo do documento e a barra de título**, e apenas com
  `data-material` confirmado pelo shell (`html[data-material] body`,
  `html[data-material] .barra`). Sem confirmação, visual Develop
  pixel-idêntico. O player (wrapper e card) e a pill seguem sólidos:
  nenhum `backdrop-filter`, nenhuma tinte alfa. O degrau do acrílico ficou
  suspenso; a referência da receita complexa segue arquivada
  (https://stackoverflow.com/q/44522299, CC BY-SA; nada copiado) e o
  diagnóstico da engine está em `docs/audits/2026-11-07-auditoria-blur-do-player.md`.
- Qualquer superfície nova com alfa parcial depois desta fatia precisa dizer
  na spec se quer material ou sólido.

### 4.4 Regra dura de camada

A UI não pede efeito, não detecta efeito e não guarda estado de efeito (R1,
R2). Se o campo não existe no contrato, o controle desabilita (R5) — aqui
não há controle: o efeito é atmosfera, nunca informação.

## 5. Gates e aceite

```powershell
npm run check
npm run test
npm run build
cd src-tauri
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Aceite funcional (hardware real, sem `tauri dev` não conta):

- Windows 11 com o sistema em modo escuro: Mica visível atrás da pill e do
  player; `set_effects` com erro (WebView2 antigo) deixa a janela sólida e
  funcional, com o erro no log.
- macOS 26+: vidro atrás das superfícies translúcidas; < 26: sólido, sem erro.
- `prefers-reduced-transparency: reduce` mantém o player sólido; a janela
  com Mica/vidro + CSS sólido continua legível.
- Capturas com capa clara e escura: textos do player legíveis; `textMuted`
  sobre material entra na decisão aberta de contraste já registrada.
- `capability_grants_exactly_the_declared_commands` e
  `window_capability_grants_only_core_permissions` verdes (nada novo).

## 6. Riscos

- WebView2 antigo sem Mica: coberto pelo fallback com log.
- Janela transparente + `visible: false` no nascimento: conferir que não há
  flash de desktop antes do primeiro paint.
- `window-state` restaurando maximizado/tela cheia com transparência: medir,
  sem presumir.
- Contraste sobre material vivo varia com o papel de parede: por isso a
  validação é com captura, não com cálculo.

## 7. Perguntas abertas (dono)

1. macOS < 26 ganha material clássico (`WindowBackground`/`Sidebar`) ou fica
   no sólido até o fim? Exige spike em Mac real antes de decidir.
2. A janela do Linux continua nativa com `BarraTitulo` própria (pendência da
   fatia da janela) — algum efeito lá, ou nunca?
3. Fail fechado ou aberto se `set_effects` falhar no Windows: hoje a spec diz
   log + sólido; confirmar que nunca bloqueia a abertura.
