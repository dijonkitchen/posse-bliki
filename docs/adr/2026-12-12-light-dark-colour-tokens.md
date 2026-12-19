# 2026-12-12 — Colour tokens written once, with light-dark()

- Date: 2026-12-12
- Status: Accepted; picking Light now sets `color-scheme: only light`,
  by [2026-12-19-light-styles-stay-light](2026-12-19-light-styles-stay-light.md)
- Decided by: JC, who replied "fix" to Claude's audit of the site
  against Chrome's Modern Web Guidance,
  which recommended this change and the one in its own PR for code blocks.

## Context

The house style switched to dark in two ways:
the operating system, through `@media (prefers-color-scheme: dark)`,
and the picker's Dark, through its `:root:is([data-style="dark"], …)` rule
(ADR 2026-10-18-style-picker).
CSS can't join a media query and a selector in one rule,
so the 14 dark token values were written out twice,
and a harness test, `pinned_dark_matches_the_dark_scheme`,
existed only to keep the two copies equal.

Both ways already set `color-scheme` on the root:
`light dark` follows the operating system, and Light or Dark pins it.
`light-dark()` reads exactly that.
It "returns the first value if the used color scheme is `light` or if no preference is set
and the second value if the used color scheme is `dark`",
and needs `color-scheme` to be `light dark`, "usually set on the `:root` pseudo-class"
([MDN: light-dark()](https://developer.mozilla.org/en-US/docs/Web/CSS/color_value/light-dark)).
It has been Baseline widely available since 2026-11-13:
Chrome 123, Firefox 120, Safari 17.5
([web-features: light-dark()](https://web-platform-dx.github.io/web-features-explorer/features/light-dark/)).

## Decision

- Each semantic token in `build/static/style.css` is written once,
  as `light-dark(<light>, <dark>)`, beside `color-scheme: light dark` on `:root`.
  The focus halo is one yellow in both schemes, so it stays a single value.
- Picking Light or Dark sets `color-scheme: light` or `color-scheme: dark`, and nothing else.
- The `@media (prefers-color-scheme: dark)` block and Dark's copy of the tokens go.
- `tests/harness/design.rs` checks that each token sits beside `color-scheme: light dark`
  and uses `light-dark()`, that the stylesheet has no `prefers-color-scheme` query,
  and that Light and Dark each set only `color-scheme`.
  `pinned_dark_matches_the_dark_scheme` goes, with nothing left to compare.

## Consequences

- The colour section of the stylesheet goes from 62 lines to 28,
  and the harness loses a test and a helper.
- Pages look the same. Screenshots of the home page and a note with code,
  in all 20 styles, with the system light and dark, JavaScript on and off,
  and Light and Dark picked without JavaScript,
  matched today's build pixel for pixel (88 of 88).
- The styles in `build/static/themes/` set every token and their own `color-scheme`,
  so they're unchanged.
- The oldest browsers with full colour move from those with `:has()`
  (Safari 15.4, Chrome 105, Firefox 121; ADR 2026-10-28-modern-js-style-picker)
  to Safari 17.5 and Chrome 123.
  In an older browser every token is invalid where it's used,
  so the page keeps its fonts and layout but shows the browser's own colours:
  black on white, or white on near-black when the system is dark,
  with links the colour of the text.
  It stays readable.
- No `@supports` fallback, which the Modern Web Guidance dark mode guide suggests,
  since it would bring back the second copy of the palette.
- A token resolves where it's used, from that element's `color-scheme`.
  Every element inherits the root's, so that is the one switch.
- `light-dark()` takes only colours (and, newer, images).
  A light or dark value of any other kind, such as a font weight,
  would still need the media query.

## Alternatives considered

- **Keep the two copies and the test.** Works, and costs readers nothing,
  but every change to a dark colour is made twice,
  and a third way to turn dark on would need a third copy.
- **Add the `@supports` fallback.** Full colour on older browsers,
  at the price of the duplicate palette this change removes.
- **A `<meta name="color-scheme">` that the picker rewrites**, as the guidance's dark mode toggle guide does.
  The picker already sets `<html data-style>` for every style,
  so that would be a second mechanism for two of its 20 options.
