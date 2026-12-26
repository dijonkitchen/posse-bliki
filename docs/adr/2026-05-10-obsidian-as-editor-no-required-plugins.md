# 2026-05-10 — Obsidian as editor, no required plugins

- Date: 2026-05-10
- Status: Accepted; wikilinks replaced by [2026-10-16-relative-markdown-links](2026-10-16-relative-markdown-links.md), its tag syntax dropped by [2026-11-06-drop-tags](2026-11-06-drop-tags.md); the vault now carries the Linter plugin, which stamps `updated_at`, by [2026-11-12-obsidian-stamps-updated-at](2026-11-12-obsidian-stamps-updated-at.md); the vault moved to the repo root, with its settings committed, by [2026-11-14-vault-at-repo-root](2026-11-14-vault-at-repo-root.md); the vault carries Templater, which starts a new note with an unticked `published` box, by [2026-11-27-new-note-template](2026-11-27-new-note-template.md), until Obsidian's built-in setting replaced it, by [2026-12-26-built-in-new-note-template](2026-12-26-built-in-new-note-template.md); see [2026-11-06-scaffold-adrs-decided](2026-11-06-scaffold-adrs-decided.md)

## Context

The vault must be editable by a tool that supports wikilinks, backlinks,
and search at the editor level — Obsidian is the obvious fit. But
Obsidian has a deep plugin ecosystem; depending on plugins for content
correctness would mean the vault only renders correctly inside Obsidian.

## Decision

The vault uses **only standard markdown plus Obsidian's native wikilink
and tag syntax**. No required community plugins. The build does not
read any Obsidian-specific files (`.obsidian/`, canvases, etc.) — they
are ignored.

Personal Obsidian setup (themes, hotkeys, plugins) is the user's choice
and lives in `.obsidian/` (mostly gitignored).

## Consequences

- Notes open identically in any markdown editor: VS Code, Logseq, Helix,
  vim, GitHub's web view.
- The vault survives Obsidian itself disappearing.
- Build is simpler: it only knows about `.md` files.
- Cost: features that some Obsidian users rely on (Dataview queries,
  templater, etc.) are inert in the published site. By design.

## Alternatives considered

- **Allow Dataview.** Tempting — it makes index pages dynamic. Rejected:
  it ties content correctness to a plugin. If we want auto-generated
  index pages, do it in `build/` from the same data Dataview would use.
