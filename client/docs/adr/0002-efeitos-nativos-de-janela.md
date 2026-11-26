# ADR 0002 — Efeitos nativos de janela via API pública do Tauri

Status: proposto em 2026-11-07.

Complementa o ADR 0001 do cliente (`0001-shell-and-router.md`) e a spec de
atmosfera do design (`talune-design/docs/specs/2026-11-07-atmosfera-player.md`).
Decisão medida contra o `tauri` 2.12.5 fixado no `Cargo.lock`.

## Contexto

O player ganhou blur por token (`--tl-size-player-blur`, fatia Windows) com
fallback sólido. Falta a camada da janela: Mica no Windows 11 e o equivalente
no macOS, mantendo o mesmo contrato visual (fundo sólido do token como base,
translucidez só onde o CSS já é translúcido) e sem API privada — a propriedade
`-apple-visual-effect` exige o pref privado `useSystemAppearance` e custa a
aprovação na App Store.

## Verificação do `tauri::window::Effect` (docs.rs, 2.12.5)

| Item | Evidência |
| --- | --- |
| Versão fixada | `tauri` 2.12.5 no `Cargo.lock` (`src-tauri`) |
| Licença | Apache-2.0 OR MIT (página docs.rs do crate) |
| `Effect` | `#[non_exhaustive]`, 29 variantes |
| Windows | `Mica`, `MicaDark`, `MicaLight`, `Tabbed`, `TabbedDark`, `TabbedLight`, `Blur`, `Acrylic` |
| macOS clássico | `AppearanceBased`, `Light`, `Dark`, `MediumLight`, `UltraDark`, `Titlebar`, `Selection`, `Menu`, `Popover`, `Sidebar`, `HeaderView`, `Sheet`, `WindowBackground`, `HudWindow`, `FullScreenUI`, `Tooltip`, `ContentBackground`, `UnderWindowBackground`, `UnderPageBackground` |
| macOS 26.0+ | `LiquidGlassRegular`, `LiquidGlassClear` (públicos, sem pref privado) |
| Builder | `EffectsBuilder::effect` / `effects`, `state` (só macOS), `radius` (só macOS), `color` (só Windows), `clear_effects` |
| Aplicação | `Window::set_effects` em runtime, no `setup` do shell; efeito só compõe com a janela transparente (`transparent: true`) |

## Decisão

1. Windows: `Effect::MicaDark` como padrão da janela (não `Mica`: o produto
   é dark-only e valida com o sistema em dark. O frame segue
   `"theme": "Dark"`), sem `color`.
2. macOS 26+: `Effect::LiquidGlassRegular` (não `Clear`: o regular segura o
   contraste dos textos do player; o claro é transparente demais para texto).
   macOS < 26: sem efeito — vale o sólido atual até o spike em Mac real
   decidir o material clássico.
3. Mobile e Linux: sem efeito; vale o CSS (`backdrop-filter` + sólido).
4. Aplicação no `setup` de `src-tauri/src/lib.rs`, junto ao
   `set_decorations(false)` do Windows: `#[cfg(windows)]` e
   `#[cfg(target_os = "macos")]`, com erro de `set_effects` registrado em
   `eprintln!` e janela seguindo sólida (mesmo padrão dos erros já
   existentes no `setup`).
5. `"transparent": true` na janela `main` do `tauri.conf.json`. A base opaca
   continua garantida pelo CSS (`--tl-color-background` em `base.css` e os
   wrappers sólidos); e o fundo do documento e a barra de título abraçam o material
   nativo; o player (barra e pill) segue sólido.
6. Nenhum comando Tauri novo, nenhuma capability nova, nenhum DTO novo: o
   efeito é decidido no Rust, a UI não infere nem pede nada (regra dura R1).

## Consequências

Positivas:

- Material nativo por SO com uma chamada pública por plataforma, sem
  dependência nova e sem risco de review de loja.
- No Tahoe, os materiais públicos já rendem Liquid Glass; no Windows 11, Mica
  real do DWM em vez de imitação por CSS.
- O fallback é o estado atual: se o efeito falhar, a janela segue sólida e
  funcional.

Negativas:

- Janela transparente muda o que aparece onde o CSS vazar transparência:
  exige a auditoria de fundos da spec antes de ligar.
- `textMuted` sobre `surface` já está em 4.08 (decisão aberta); texto sobre
  material nativo precisa de revalidação com captura, não de cálculo.
- Validação real exige hardware: Windows 11 com WebView2 evergreen e Mac
  real (a rota já registra que runtime de Mac nunca foi validado).

## Alternativas rejeitadas

- `-apple-visual-effect` + pref privado `useSystemAppearance`: funciona, mas
  é API privada — rejeição na App Store. Serve só como referência de
  comportamento (demo MIT em `labs`, nunca no produto).
- `Acrylic` na janela inteira: rejeitado por agora — o padrão da janela é
  Mica; Acrylic por componente exige janela separada para o player
  (spike futuro, não nesta fatia).
- `Tabbed`/`TabbedDark`: variante para titlebar nativa; temos barra própria.
- Vendorizar `liquidglassjs`: refração por SVG/WebGL no WebView custa bateria
  e quebra contraste; o blur por token já entrega o efeito do player.
- Ficar no sólido: preserva contraste, mas abdica do objetivo do produto
  (blur como o do TIDAL, nativo por SO).

## Gatilho de reversão

Se o Mica borrar texto em WebView2 evergreen, se o vidro claro do Tahoe
derrubar contraste abaixo do aceito com captura, ou se a janela transparente
vazar desktop em alguma superfície, a reversão é local: remover o
`set_effects` e o `transparent`, que devolve o sólido atual. Token, CSS do
player e contrato não mudam.
