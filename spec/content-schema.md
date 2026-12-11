# Content schema

Every file in `content/` is markdown with YAML front-matter.
Only a file with `published: true` is on the site;
the build skips every other one (see [Publishing](#publishing)).

The machine-readable schema lives at [`content-schema.json`](content-schema.json)
(JSON Schema, draft 2020-12). Tests validate every note against it.

## Locations

| Path | Kind | Template | h-entry? |
|---|---|---|---|
| `content/index.md` | home | `home.html` | no (h-card instead) |
| `content/<page>.md` | page | `page.html` | no |
| `content/blogroll.md` | page, also `/blogroll.opml` | `page.html` | no (see [feeds.md](feeds.md)) |
| `content/now.md` | page, a [now page](https://nownownow.com/about) | `page.html` | no (see below) |
| `content/follow.md` | page, how to follow in a feed reader | `page.html` | no (see [feeds.md](feeds.md)) |
| `content/bio.md` | page, the work bio; opens with the author's photo | `page.html` | no (ADR 2026-11-06-h-card-photo) |
| `content/notes/**/*.md` | post, or an evergreen note (see below) | `post.html` | yes |

Images go in `content/images/` and are linked as `/images/<file>`
(see [performance.md](performance.md)).

The directory determines the kind. No `type:` field needed in front-matter.

`content/now.md`, when published, is linked from every page's header, and
`content/follow.md` and `content/blogroll.md` from every page's footer
(ADR 2026-11-05-now-in-the-header, ADR 2026-11-05-follow-with-a-feed-reader). The now page must have `updated_at` (the build fails
without it), shown under its title as "Updated <date>", since a now page
is only as good as its date (ADR 2026-11-01-now-page).

`TODO(JC)` marks a placeholder still to fill in. No published page may
contain one; leave the note's `published` unticked until it's filled in.

## Front-matter fields

| Field | Type | Required | Notes |
|---|---|---|---|
| `published` | bool | yes, to be on the site | Only `true` puts the file on the site. See [Publishing](#publishing). |
| `title` | string | yes | Maps to `<title>` and `p-name`. |
| `created_at` | UTC datetime, or a day | yes for posts | When the note was made. Maps to `dt-published`. Evergreen notes omit it; on a page the build ignores it. See [`created_at`](#created_at). |
| `updated_at` | UTC datetime, or a day | yes for evergreen notes | Maps to `dt-updated`. Moves the note up Home and Notes. See [`updated_at`](#updated_at). |
| `summary` | string | no | Maps to `p-summary` and `<meta name=description>` (else an excerpt of the text is used). |
| `aliases` | string[] | no | Old slugs that should redirect to this page. |
| `syndication` | url[] | no | URLs of POSSE copies. Maps to `u-syndication`. |

Unknown fields are an error — fail loudly, fix in the schema if you want a new one.
There is no `tags` field: notes relate through links, not tags
(ADR 2026-11-06-drop-tags).
Remove it from a note promoted from Obsidian.

## Publishing

`published: true` puts a file on the site,
and Obsidian shows it as a checkbox in the note's properties
(ADR 2026-11-14-published-checkbox).
The build skips every file without it before checking anything else:
no page, no listing, no feed item, no sitemap entry, no alias, no webmention,
and no check of its other fields or its links.
So a new note in `content/notes/` stays off the site,
however unfinished, until its box is ticked;
then it must pass every check below.
Front matter that isn't YAML at all still fails the build,
since then the build can't tell whether the file is published.

- `published` must be `true` or `false`.
  A quoted `"true"` fails the build.
- The field used to be `draft`, which did the opposite.
  The build stops on `draft` in a published file and says to drop it.

## Evergreen notes and the order of lists

A note in `content/notes/` needs `created_at`, `updated_at`, or both
(ADR 2026-11-07-evergreen-notes):

- With `created_at`, it is a post:
  listed on Home and `/notes/`, and carried by the RSS and JSON feeds,
  so the deploy syndicates it.
- With `updated_at` and no `created_at`, it is an evergreen note:
  listed on Home and `/notes/` like a post, but in no feed, so never syndicated.
  Its page has `dt-updated` ("Updated <date>") and no `dt-published`.
  It is held back until its `updated_at`, like a scheduled post.
  Obsidian gives every note it edits a `created_at`,
  so an evergreen note can only be made outside Obsidian.
- With neither, the build fails.

Home and `/notes/` list notes most recently tended first:
by a note's update, or else its `created_at`, then by slug.
Each entry shows its `created_at`,
then " · updated <date>" when the note has been updated since;
an evergreen note shows only "Updated <date>".
The feeds list posts in the same order, less the evergreen notes
(ADR 2026-11-27-feeds-match-home; spec/feeds.md).

## `created_at`

`created_at` says when a note was made
(ADR 2026-11-13-created-at).

- It takes the same forms as [`updated_at`](#updated_at):
  a UTC datetime, `2026-11-13T05:19:33Z`,
  or a bare day, `2026-11-13`.
  The 67 notes from before carry bare days.
- It is the note's date: readers see its UTC day, in Holocene years,
  and it is the publish date the feeds and microformats carry
  (`pubDate`, `date_published`, `dt-published`).
  The `datetime` of its `<time>` carries the value as written;
  the feeds give a bare day as midnight UTC.
  Lists fall back to it for a note that has no update,
  and two posts on one day sort by their times.
- The vault's Obsidian settings stamp it.
  The first time Linter stamps a note in `content/` that has no `created_at`,
  it writes when the note's file was made on that device, in UTC.
  After that the value in the note stands,
  though Linter rewrites a bare day in the stamp's form, as midnight UTC.
  A page gets one too, which the build ignores.
  Anywhere else, write it by hand when you start a note;
  `date -u +%Y-%m-%dT%H:%M:%SZ` prints the time now.
- A future `created_at` schedules the post (see [Scheduled posts](#scheduled-posts)).
- The field used to be `date`.
  The build stops on the old name and says the new one.

## `updated_at`

`updated_at` says when a note was last reworked
(ADR 2026-11-12-updated-at-utc-datetimes).

- It is a UTC datetime, `2026-11-12T04:27:28Z`,
  or a bare day, `2026-11-12`.
  The seconds are optional, and `+00:00` may stand in for `Z`.
  A time in any other zone, or with no zone, fails the build:
  the build has no time zone rules, and only UTC says when without them.
- Readers see its UTC day, in the Holocene calendar like every date on the page.
  The `datetime` of its `<time>` carries the value as written,
  and the sitemap's `<lastmod>` its day.
- When two notes are compared, a day with no time stands for noon UTC,
  for `updated_at` and `created_at` alike.
- A post counts as updated once its `updated_at` is 24 hours or more
  after its `created_at`.
  A save before then is part of publishing the post,
  as is any save made while it was being written.
  It shows no "updated" and moves nothing.
  For a bare `created_at` the 24 hours end at noon UTC the day after,
  when that day, in no time zone, is over everywhere on Earth,
  so a save on the evening a post goes out in the Americas,
  already the next day in UTC, isn't an update either.
- The vault's Obsidian settings stamp it:
  the Linter plugin, committed with the vault at the repo root,
  writes the current UTC time five seconds after an edit to a note in `content/`,
  and when the note is saved
  (ADR 2026-11-12-obsidian-stamps-updated-at).
  Anywhere else, write it by hand when the text is reworked,
  and leave it alone for a typo or a formatting fix.
  The build never reads git dates.
- The field used to be `updated`.
  The build stops on the old name and says the new one.

## Scheduled posts

A note whose `created_at` hasn't come yet is left out of the
build exactly like an unpublished one: no page, no listing, no feed item, no sitemap entry, no alias, no webmention.
"Yet" is the build's UTC clock, or `--today`.
A bare day comes at the start of that day (UTC),
and a datetime at that moment.
The first build at or after it publishes the note;
the deploy workflow rebuilds daily at 06:17 UTC,
so a post goes live at the first push or daily build after its time,
with no push needed (ADR 2026-10-20-scheduled-posts).
An evergreen note is held back the same way by its `updated_at`.
A link to a scheduled note from a live one is a broken link, as for an unpublished note.

`--today` takes a day, which stands for the end of that day,
so everything due that day is in,
or a UTC datetime, for the cutoff at that moment:
`make build TODAY=2026-11-14T09:00:00Z`.

## Posts first published elsewhere

A post JC first published on another site, such as 𝕏, Threads or Bluesky,
comes over as an ordinary note
(ADR 2026-11-07-silo-posts-as-notes).
The IndieWeb calls this [PESOS](https://indieweb.org/PESOS).

- Only JC's own threads and posts that still hold up come over,
  picked by hand.
  Reposts and replies to other people stay where they are.
- A thread becomes one note, its posts joined into paragraphs.
- The note gets a `title`, like any post.
- `date` is the day the original was posted,
  so the note sorts among the notes of its time,
  not at the top of the home page.
- `syndication` lists the original's URL,
  so the page links it under "Also on"
  ([u-syndication](https://indieweb.org/u-syndication)).
- Shortened links (`t.co` and the like) are replaced by the address they lead to,
  since the shortener may not outlive the site that made it.
- A post that only links to a note already here isn't brought over.
  Its URL goes in that note's `syndication` instead.
- A few at a time:
  no more than 5 new notes in one deploy,
  so feed readers get a handful, not a flood.
  The build doesn't send webmentions for them (see [indieweb.md](indieweb.md)).

## Date format

`created_at` and `updated_at` take the forms [above](#updated_at):
a UTC datetime or a day, `YYYY-MM-DD`.
Obsidian's daily-note format is a day, so it is fine. Strings only — no implicit YAML date types, since their stringification
varies by parser.

## No raw HTML

The build escapes HTML in notes, so a tag like `<iframe>` shows as text.
Notes are Markdown only, and a raw tag in a note's prose (outside code) fails
the harness. Videos are links to the video's page, not embeds
(ADR 2026-10-28-videos-as-links).

## Emailing the author

A link to `mailto:` with no address, `[email me](mailto:)`, links to the
author's address, which the build writes in HTML character codes so the
address never appears in the repo or as plain text on the site
(ADR 2026-11-06-coded-email).

## Links between notes

Notes link with standard Markdown links to the file, relative to the linking
note: `[text](other-note.md)`, `[text](../about.md#heading)`. The same path
works on GitHub, in Obsidian and on the site (ADR 2026-10-16-relative-markdown-links).

The build rewrites each relative `.md` href to the linked note's URL, with a
`#heading` slugged the same way wikilink anchors are. A link to a file that isn't a published
note (missing, unpublished, or outside `content/`) is a build error — no silent
broken links.

Content in this repo uses no wikilinks and no site-URL links (`/other-note`)
between notes; the harness fails on either.

### Wikilinks (promoted notes)

The build still resolves Obsidian wikilinks, `[[note-name]]` or
`[[note-name|alt text]]`, so a note promoted from a wikilink vault builds.
A wikilink resolves by **filename stem** across the entire vault. Stems must be
unique (the build fails if two notes have the same stem). Unresolved wikilinks
are a build error. Convert them to Markdown links before committing.

## No tags

The site has no tags (ADR 2026-11-06-drop-tags).
A `#word` in a note's text is plain text, not a tag,
and the front-matter has no `tags` field.
To relate two notes, link one to the other.
