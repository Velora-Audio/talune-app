# Svelte styling reference

Facts from the Svelte styling docs, plus what was observed compiling with this project's Svelte 5 compiler. Source: https://svelte.dev/docs/svelte/scoped-styles

## Scoping

- `<style>` in a `.svelte` file is scoped by default. Selectors get a `svelte-hash` class (e.g. `.card` becomes `.card.svelte-1lj1c24`).
- Low-specificity selectors such as `h1 {}` or `p {}` are safe inside a scoped `<style>`.
- Observed: `@layer` inside `<style>` is preserved and the scoped selector stays inside it.
- Observed: a nested child selector is scoped through the parent. `.card { h2 { } }` builds to `.card.svelte-x { & h2:where(.svelte-x) { } }`.
- Observed: elements rendered by a child component, and DOM created at runtime by script, do not carry the parent's scope class. A parent rule stops matching them; style them with `:global()`, or from the component that renders them.
- Observed: `@scope (.card)` also works and scopes `.card`, but adds nothing over the scope Svelte already applies.

## Escape hatches

- `:global(h2)` inside a scoped rule styles descendants the component does not own: `article :global(h2) { }`. Observed: `.card :global(h2)` builds to `.card.svelte-x h2`, and `:global(.ext)` builds to plain `.ext`.
- Svelte has no per-block opt-out: keep global rules out of component `<style>` blocks.
- Prefer one layered global stylesheet imported by the app entry (`src/styles/index.css`, imported first by `src/main.ts`) over scattered `:global()` blocks. House example: `SettingsSection.svelte` uses `> :global(* + *)` for slotted children.

## Classes and children

- Passing `class` to a child component only works if the child forwards it to its root (`...restProps`), or style the child from the child.
- Because the scope class includes the child markup in the parent's selectors, styles can cascade from parent to child. Keep parent selectors specific to what the parent owns.

## Dynamic values

- Prefer `class:` directives for state (`<div class="box" class:red={isRed}>`).
- For values that come from script, set them as CSS variables via `style:` directives (`<div style:--gap={gap}>`).

## Cascade order

- Global order is declared once in `src/styles/index.css` (`tokens, base, utilities`), imported first by the app entry.
- Unlayered component `<style>` blocks beat every layered rule, so wrap component rules in `@layer` (e.g. `@layer components`) before relying on layer order.
- Layer order follows the first appearance in the cascade. A bare `@layer a, b, c;` order statement with no rules of its own can be dropped from built CSS; confirm the order in the built output before relying on it.

## Bundling

- Vite minifies and splits CSS per page and shared chunks.
- Avoid `?raw` and `?url` CSS imports. They skip the bundler's CSS handling.
