# 2026-12-19 — Light styles say `only light`

- Date: 2026-12-19
- Status: Accepted; amends [2026-12-12-light-dark-colour-tokens](2026-12-12-light-dark-colour-tokens.md) (what picking Light sets)
- Decided by: JC, who asked for this fix as a pull request,
  to be checked on an iPhone before it merges,
  after Claude's weekly web developments scan flagged Safari 27.3's Adaptive Dark Mode.

## Context

Safari 27.3 (2026-12-14) added Adaptive Dark Mode.
"When enabled by a user, Safari adapts light websites and presents them as dark"
([WebKit: Introducing Adaptive Dark Mode](https://webkit.org/blog/18541/introducing-adaptive-dark-mode/)).
It is offered to readers whose system appearance is dark.
WebKit names two ways a page says it should be left alone:
`color-scheme: light dark`, where "Adaptive Dark Mode does not change a thing",
and `only light`, which says the page supports light
and should "`only` be displayed in light mode",
in a meta tag or in CSS on `:root`.
A third-party test found that plain `light`, without `only`,
does not stop the repaint
([azukiazusa: Adaptive Dark Mode](https://azukiazusa.dev/en/blog/safari-adaptive-dark-mode/)).

The house style already says `light dark` on `:root`, so Auto is left alone.
But picking Light set `color-scheme: light`,
and so did the 11 light themes in `build/static/themes/`
(Apothecary, Broadsheet, Doctor Who, Facebook, GeoCities, Jekyll,
Mid-Century, Solarized Light, Steel, Tranquille, Xanga).
A reader with Adaptive Dark Mode on who picked one of them
got it repainted dark by Safari's guesswork:
Broadsheet's salmon paper, GeoCities' grey tiles and rainbow rule
recoloured to whatever its analysis chose.

Chrome on Android has the same kind of feature, Auto Dark Theme,
for readers who turn on "Apply Dark themes to sites, when possible",
and it is opted out of the same way, with `color-scheme: only light` on `:root`
([Chrome: Auto Dark Theme](https://developer.chrome.com/blog/auto-dark-theme)).

## Decision

- Picking Light sets `color-scheme: only light`.
- Every light theme sets `color-scheme: only light` in place of `light`.
- Dark and the six dark themes keep plain `color-scheme: dark`:
  these features darken light pages and leave dark ones alone.
- `tests/harness/design.rs` checks that Light pins `only light`,
  and, in `light_styles_stay_light`, that every `color-scheme`
  in the house style or a theme that is light alone says `only light`,
  so a new light theme can't forget it.

## Consequences

- A reader who picked a light style sees it as drawn,
  with Adaptive Dark Mode or Chrome's Auto Dark Theme on.
  One who wants it dark can pick Auto or Dark from the same menu.
- A reader who never picked a style gets Auto, which follows the system,
  so is already dark when Safari would offer the feature. Unchanged.
  The one light seasonal style, Doctor Who on 23 November,
  and a light style drawn on 1 April, now stay light for such a reader too:
  they are the site's deliberate look for that day, and the menu still offers Auto.
- `only` changes nothing else.
  The used scheme is still `light`, so every browser without such a feature
  draws the pages as before.
- `only` is understood by Safari 13, Firefox 96 and Chrome 98 and later
  ([MDN browser-compat-data 8.1.14](https://github.com/mdn/browser-compat-data), `css.properties.color-scheme.only`).
  Chrome 85 to 97 drop the whole declaration as invalid,
  so a light theme there would fall back to the root's `light dark`.
  That is already below the site's full-colour floor of Chrome 123
  (ADR 2026-12-12-light-dark-colour-tokens), so there's no fallback line.
- Checked in Chromium with Auto Dark Theme emulated
  (DevTools' "Emulate auto dark mode") and the system dark:
  before, all 12 light styles were repainted dark;
  after, none were, and Auto and the dark themes were untouched.
  With it off, every page matched today's build pixel for pixel,
  bar Doctor Who's blinking lamp.
- Safari hides the repaint from scripts, by design,
  so no test here can see it.
  The harness checks the declarations;
  Safari's repaint itself is checked by hand on an iPhone.

## Alternatives considered

- **Leave it.** No change, but readers who chose a light style
  get Safari's dark guess of it instead.
- **`light dark` on the light themes.** Also leaves them alone in Safari,
  but tells browsers the theme has a dark half it doesn't have,
  so form controls and scrollbars would turn dark on light paper.
- **A `<meta name="color-scheme" content="only light">`.**
  It covers the whole page, but Auto must follow the system,
  so the style picker would have to rewrite it for each pick:
  a second mechanism beside `<html data-style>`
  (the same reason ADR 2026-12-12-light-dark-colour-tokens gave).
- **A plain `color-scheme: light;` line before each `only light`.**
  Only helps Chrome 85 to 97, below the colour floor, and doubles the change.
- **`only dark` on the dark styles too.** Nothing lightens dark pages today.
  Worth adding if a browser ships an adaptive light mode.
