# 2026-12-26 — Obsidian's own setting starts a new note from the template

- Date: 2026-12-26
- Status: Accepted; supersedes how the template is applied in
  [2026-11-27-new-note-template](2026-11-27-new-note-template.md)
  (the template itself, and `created_at` as the time to publish, stand)
- Decided by: JC, who asked for the swap to be prepared as a pull request,
  after Claude's weekly web developments scan found the new setting,
  and asked whether the built-in one does all the same things
  and whether tests make sure of it.

## Context

The vault carried Templater for one job:
to start a new note with an empty `title` and an unticked `published` box.
In November no built-in feature could do that without a command for every note.

Obsidian 1.16, public on desktop and mobile since 2026-12-22, can:
"Choose a note whose contents are added to every blank note you create,
such as from **New note**, the File explorer, Canvas,
or a link to a note that doesn't exist yet"
([Obsidian Help: Settings](https://obsidian.md/help/settings),
[1.16 desktop](https://obsidian.md/changelog/2026-12-22-desktop-v1.16.2/),
[1.16 mobile](https://obsidian.md/changelog/2026-12-22-mobile-v1.16.2/)).

Templater cost 455 KB of someone else's JavaScript,
which "will inherit Obsidian's access levels"
([Obsidian Help: Plugin security](https://obsidian.md/help/plugin-security))
and which Dependabot doesn't update,
and a switch that each device kept to itself, so it had to be turned on by hand on each one.
The template has no Templater commands in it, so it works as it is.

## Decision

- **`.obsidian/app.json` sets `"newFileTemplate": "templates/new-note.md"`.**
  That is what Obsidian 1.16.2 writes for
  *Settings → Files and links → Default template for new notes*.
  Obsidian's help doesn't name the key, so it was read from the file
  after choosing the template on the settings screen.
- **Templater leaves the vault:** its folder and its line in `community-plugins.json`.
- **The harness checks our half** (`tests/harness/obsidian.rs`):
  the setting names a template that exists and starts unticked,
  and a note made from it is skipped while unticked and builds once it has a title and is ticked.
  It can't check that Obsidian fills in the note, which is Obsidian's code.

That other half was checked by hand on 2026-12-26,
in Obsidian 1.16.2 for Linux on copies of the vault, one with each setup:

| New file | Templater 2.27.0 | Built-in |
| --- | --- | --- |
| "New note" command | template | template |
| "New note" on a folder in `content/` | template | template |
| Link to a missing note, quick switcher, `obsidian://new` | template | template |
| "New note" in the mobile layout (desktop emulation) | not run | template |
| Text sent by `obsidian://new?content=` | text only | text only |
| Note named `templates.md` | **empty** | template |
| "New note" on a folder outside `content/` | empty | **template** |
| Empty file put there by something else, such as a pull | template | **empty** |

Linter stamped `created_at` and `updated_at` a few seconds after typing with both.
It hasn't been checked on a phone, nor with notes shared into Obsidian from another app.

## Consequences

- One fewer plugin to trust and update, 455 KB less in the repo, and no new code.
- The setting is in git, so it reaches every device with a pull.
  Obsidian picked up a changed `app.json` without a restart.
  Restart it once after this change, to unload Templater.
- **Every device needs Obsidian 1.16.**
  An older one makes empty notes, which the build skips (ADR 2026-11-14-published-checkbox),
  so nothing is published by mistake.
  Obsidian 1.15.1 ignored the setting and kept it when it saved `app.json`,
  so a device that is behind doesn't undo it for the others.
- The setting covers the whole vault, not only `content/`.
  New notes already land in `content/notes/`,
  so this shows only in a note made on purpose in a folder such as `docs/`,
  where the front matter has to be deleted.
- An empty file that something other than Obsidian makes stays empty, and unpublished.

## Alternatives considered

- **Keep Templater.**
  It works, and it can do more (dates, prompts, a template per folder),
  but this vault uses none of that,
  and a plugin that can run code from a note is a lot of power for two lines of front matter.
- **Keep Templater installed but off, as a fallback.**
  The code would still need trusting and updating.
  Reverting this change brings it back.
- **A template per folder**, so a note in `docs/` starts empty.
  The built-in setting has one template for the vault,
  and that case is too rare to carry a plugin for.
