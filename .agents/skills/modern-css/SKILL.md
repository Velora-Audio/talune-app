---
name: modern-css
description: Opinionated rules for writing CSS in Svelte components. Use whenever CSS is written, refactored or reviewed in a Svelte project, when styling a .svelte component, adding a global stylesheet, scoping styles, building layouts, fluid type and spacing, colors, dark mode, motion, or when asked to "style this component", "make this responsive", "clean up the CSS" or "set up base styles" in Svelte. Adapts the moderncss/skills rules to Svelte's scoped styles, cascade order and build output.
license: MIT
compatibility: Requires the modern-web-guidance skill (npx skills add GoogleChrome/modern-web-guidance).
metadata:
  tags: svelte, css, modern-css, baseline, cascade-layers, scoped-styles, oklch, logical-properties, container-queries
  derived-from: https://github.com/moderncss/skills
---

# Modern CSS for Svelte

Rules for modern CSS in Svelte. They keep the rules of the original `modern-css` skill and change the ones where Svelte already does the job or where its build changes the outcome.

These rules sit on top of [Modern Web Guidance](https://developer.chrome.dev/docs/modern-web-guidance), which explains what each CSS feature does and how to fall back. Where the two disagree, these rules win.

Browser support policy: features within Baseline Newly Available are used natively, without `@supports` fallbacks, as progressive enhancement.

## What changes in Svelte

| Original rule | In Svelte |
|---|---|
| `@scope` for every component | Dropped. A component `<style>` is already scoped. Use `:global()` or a component-owned style for content the component does not own. |
| Every rule in a `@layer` | Kept, and stricter: scoped component styles are unlayered unless you wrap them, and unlayered rules beat every layer. |
| `1rem` is 16px | Holds here. The project sets no root `font-size`, so the browser default (`100%`) applies and `1rem` is 16px. Re-check before assuming if a root size is ever added. |
| Linter enforces most rules | `stylelint-config-modern` covers logical properties, display notation, `oklch` and nesting notation. The project config adds media ranges (`media-feature-range-notation: 'context'`) and `.svelte` coverage (`postcss-html`); `@layer` discipline, nesting cohesion and fluid `clamp()` remain review rules. |

## Rules

### Architecture

#### Scoping (`<style>` in `.svelte`)

- **Rule**: Put component styles in the component's own `<style>`. Do not add `@scope` inside it.
- **Constraint**: Avoid component CSS in global files, `:global()` for the component's own elements, and `@scope` in `.svelte` files.
- **Rationale**: Svelte rewrites selectors with a scope class (e.g. `.card` becomes `.card.svelte-1lj1c24`, verified with this project's Svelte 5 compiler), so scope is already enforced. `@scope` only duplicates it.
- **Not reached by scope**: Elements rendered by a child component and DOM created at runtime by script (slider pagination, cloned items) do not carry the parent's scope class. Style them with `:global()`, or from the component that renders them.
- **Known edge**: A nested selector such as `.card { h2 { } }` compiles to `.card.svelte-x { & h2:where(.svelte-x) { } }` (verified): the inner selector also matches headings inside child components and slots. Use a class on the element, or `:global()` with intent, when that matters.
- **Reference**: [references/svelte-styling.md](references/svelte-styling.md).

#### Organizing styles (`@layer`)

- **Rule**: Declare the layer order once, in the stylesheet imported first by the app entry (`src/styles/index.css`: `tokens, base, utilities`), and put every rule in a layer, including rules inside a component `<style>`.
- **Constraint**: Avoid unlayered rules, including unlayered component styles.
- **Rationale**: Layer order alone then decides conflicts. Verified: `@layer` inside a Svelte `<style>` survives compilation and the scoped selector stays inside it.
- **Example**:

```css
@layer tokens, base, utilities;
```

```svelte
<style>
  @layer components {
    .card {
      padding: clamp(1rem, 0.5rem + 2cqi, 2rem);

      &:hover {
        box-shadow: var(--shadow-raised);
      }
    }
  }
</style>
```

- **Check**: After a build, confirm the order in the built CSS before relying on it. Vite splits CSS into chunks, and layer order follows the first appearance in the cascade. A bare order statement with no rules of its own can be dropped from the built CSS; keep the order statement in a stylesheet that also holds at least one rule, or declare it in a way that survives the build.

#### Nesting rules and at-rules (`&`)

- **Rule**: Nest rules and at-rules inside their parent rule. Write `&` for attached selectors (`&:hover`, `&.is-open`, `&::before`) and omit it for combinators (`b`, not `& b`).
- **Constraint**: Avoid unnested selectors such as `a {} a:hover {}`. Never write `&--modifier` or `&__element`: that is Sass, it is invalid in native CSS, and the browser drops the whole rule without an error. Write `&.block--modifier`.

#### Ranged queries (`20em < width <= 40em`)

- **Rule**: Use range syntax for size queries, with ranges that do not overlap.
- **Constraint**: Avoid `min-width`/`max-width` and overlapping ranges.

### Linting (`stylelint`)

- **Rule**: Lint `src/styles/*.css` **and** `src/**/*.svelte` through `stylelint-config-modern` plus the project glue in `client/stylelint.config.js`. The `.svelte` override (`customSyntax: 'postcss-html'`, so `<style>` blocks are parsed) adds range enforcement (`media-feature-range-notation: 'context'`), `declaration-block-no-duplicate-properties` (allowing `100vh; 100dvh` fallbacks) and `property-no-unknown` for typos. The component-CSS contract (`scripts/lint-svelte-css.mjs`, same rules as `src/styles/css-contrato.test.ts`) runs beside it in `npm run lint:css`.
- **Constraint**: Acceptance criterion for a new rule: every consuming file lints green; a rule that flags intended patterns only lands after those are fixed.
- **Rationale**: Media feature rules never reach custom property names (`--max-width` is unaffected).

### Layout

#### Flow-relative layout

- **Rule**: Use flow-relative properties (`padding-block-start`, `inset-inline`, `inline-size`), units (`cqi`, `vi`) and keywords (`text-align: start`).
- **Constraint**: Avoid physical equivalents (`padding-top`, `width`, `vw`, `text-align: left`).
- **Enforced by**: `stylelint-config-modern`.

#### Two-value display

- **Rule**: Use `display: block flex`, `inline grid`, `inline flow-root`.
- **Constraint**: Avoid `flex`, `grid`, `inline-block`, `inline-flex` as single values.
- **Enforced by**: `stylelint-config-modern`.

#### Fluid spacing (`cqi`)

- **Rule**: Size spacing with container units, clamped where it needs a floor or ceiling. Give the container `container: name / inline-size`.
- **Constraint**: Avoid fixed `px`/`rem` spacing, except for hairlines and borders.
- **Svelte note**: `container-type` goes on the component root, so each Svelte component declares its own container.

#### Auto-growing text areas (`field-sizing: content`)

- **Rule**: Use `field-sizing: content` on text areas with an explicit `inline-size` and `min-block-size`/`max-block-size` in `lh`.

### Typography

#### Fluid type sizes (`clamp()`)

- **Rule**: Use `clamp()` with container units and a `rem` term in the central value. The ratio grows with the container, for example 1.125 on narrow and 1.25 on wide containers.
- **Constraint**: Avoid fixed font sizes and central values without `rem`.
- **Root size**: Do not assume it. Read the project's `html { font-size }` and convert with it. Here no root size is set (browser default `100%`), so `1rem` is 16px and the examples apply as written.
- **Percent, not px**: Keep the root in `%` or `rem`-friendly units, never `px`, so user font-size settings and zoom still apply.

#### Widow and orphan words (`text-wrap`)

- **Rule**: `text-wrap: balance` on headings, `text-wrap: pretty` on other text.
- **Constraint**: During a migration this rule is suspended: keep whatever the legacy text already had and do not add `text-wrap` to text that lacked it, since it changes line breaks. Apply the rule afterwards, in its own commit gated by a visual diff.

### Colors

#### Perceptual uniform lightness (`oklch()`)

- **Rule**: Use `oklch()` for all colors.
- **Constraint**: Avoid hex, `rgb()`, `hsl()`.
- **Enforced by**: `stylelint-config-modern`.

#### Respecting color preferences (`light-dark()`)

- **Rule**: Use `light-dark()` for every color that differs between schemes, and set `color-scheme` on `:root`.
- **Constraint**: Avoid `prefers-color-scheme` blocks that redeclare colors.

#### Relative color functions

- **Rule**: Derive related colors with `oklch(from var(--primary) l c h)` or `color-mix(in oklab, ...)`.
- **Constraint**: Avoid hardcoding colors that relate to other colors.

### Motion

#### Respecting motion preferences

- **Rule**: Wrap large animations in `@media (prefers-reduced-motion: no-preference)`.
- **Constraint**: Avoid `prefers-reduced-motion: reduce` overrides. When migrating legacy CSS, do not mechanically convert an existing `reduce` block into a `no-preference` wrapper: the two are not equivalent (one disables, the other gates), so check the result with reduced motion on and off before accepting the diff.
- **JS animation**: Prefer CSS and the Web Animations API (`element.animate()`) over an animation library. Check the same media query in script with `matchMedia`.

## Applying these rules

When asked to author, refactor or review CSS in a Svelte project:

1. Find the root `font-size` before writing any `rem`.
2. Decide the home of each rule: component `<style>` for component styles, one global layered stylesheet (`src/styles/`) for tokens, reset and base.
3. Apply the rules above to every touched rule, not only the lines you edit.
4. Retrieve the Modern Web Guidance guides for the task and apply them within these rules.
5. Run the project's CSS lint (`npm run lint:css`; it covers `.svelte` `<style>` blocks) on the changed files and fix what it reports.
6. Build, then inspect the built CSS for layer order and the scope class.

## References

- [references/svelte-styling.md](references/svelte-styling.md): scoping, `:global()`, global styles in `src/styles/`, cascade order, CSS bundling.
