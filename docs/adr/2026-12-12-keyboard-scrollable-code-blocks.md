# 2026-12-12 — Code blocks a keyboard can scroll, in Safari too

- Date: 2026-12-12
- Status: Accepted
- Decided by: JC, who replied "fix" to Claude's audit of the site
  against Chrome's Modern Web Guidance,
  which recommended this change and the `light-dark()` one in its own PR.

## Context

On a phone-width screen, 10 of the site's 11 code blocks run wider than the screen
and scroll sideways (Garden, hotkeys, classes, data, enums; measured at 360 CSS pixels).
The same happens on a desktop zoomed in:
"320 CSS pixels is equivalent to a starting viewport width of 1280 CSS pixels wide at 400% zoom"
([WCAG 2.1, Understanding Reflow](https://www.w3.org/WAI/WCAG21/Understanding/reflow.html)).

A keyboard scrolls whatever has focus, and a `<pre>` holds nothing that takes focus.
Chrome makes such a box focusable on its own:
"From Chrome 130, scrollers are keyboard focusable by default if they have no keyboard focusable children",
shipped in Chrome 132
([Chrome for Developers](https://developer.chrome.com/blog/keyboard-focusable-scrollers)).
Firefox "treats scrolling areas as tab-stops by default",
but Safari "still doesn't support natively focusable scrolling regions"
([Adrian Roselli, updated 2026-01-26](https://adrianroselli.com/2022/06/keyboard-only-scrolling-areas.html);
[WebKit bug 277290](https://bugs.webkit.org/show_bug.cgi?id=277290), still open).
So a Safari reader using a keyboard can't read the end of those lines,
which fails WCAG 2.1.1 (Keyboard).

The Modern Web Guidance HTML guide says to add `tabindex="0"` to a `<pre>` that scrolls,
and also `role="region"` with an accessible name.

## Decision

- The build gives every `<pre>` in a note's HTML `tabindex="0"`,
  in `build/site.rs` beside the other touches it makes to rendered Markdown.
  Content holds no raw HTML, so every `<pre>` there is a code block.
- The Markdown renderer stays a faithful port of markdown-it-py; the attribute isn't added there.
- No `role="region"` or `aria-label`: there is no natural name for each code block,
  and a generic one, said on every block, would be noise.
- `tests/harness/design.rs` checks every `<pre>` on every page carries it;
  `spec/design.md` lists it.

## Consequences

- Safari keyboard users can tab to a wide code block and scroll it with the arrow keys.
  `:focus-visible` already draws the yellow halo and ink ring around it.
- On a wide screen none of the 11 blocks overflow,
  so there each is a tab stop that scrolls nothing. Eleven stops on five pages.
- Chrome no longer focuses a scroller on its own once it has a tabindex,
  so behaviour is the same in every browser.
- The feeds carry the attribute too. Readers that keep it get the same benefit;
  readers that strip attributes lose nothing.
- When WebKit ships focusable scrollers, this can go, with this ADR superseded.

## Alternatives considered

- **Wrap long lines** (`white-space: pre-wrap`). No scrolling, so nothing to reach,
  but the hotkeys blocks are lined up in columns and would scramble on a phone.
- **Only the blocks that overflow.** The build can't know a reader's screen width;
  guessing from line length adds a rule for a few tab stops.
- **Wait for WebKit.** A fix was linked to the bug in June 2026 and hasn't shipped.
