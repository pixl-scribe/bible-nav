# Architecture

How Bible Nav is put together, and the rules that keep it that way. Each
rule has its reason; when a case isn't covered, follow the reason. The
project's goals are in [GOALS.md](../GOALS.md): preservation and accuracy
first, then a small, fast app that works offline on modest hardware.

## The parts

| Part | What it does |
|---|---|
| `src-tauri/` (Rust) | Opens and checks modules, runs every query, builds search indexes, downloads modules. Small on purpose. |
| `src/` (SvelteKit, Svelte 5) | Everything the reader sees: layout, tabs, menus, tooltips, translations. |
| [bible-nav-modules](https://github.com/pixl-scribe/bible-nav-modules) | A separate project that builds and signs the modules. The module format is a contract between the two. |

The app is Tauri 2: the system's own web engine draws the page, and Rust
does the rest. There is no server; the app works fully offline.

## Rules for the Rust side

- **Rust is the only code that opens a module.** The page asks through
  Tauri commands (`src-tauri/src/modules/commands.rs`), and every command
  takes a module *id*, never a path, a file name or SQL. *Why: one place to
  check and open files, and nothing the page sends can reach the disk or
  the database directly.*
- **Check before opening.** A module is opened only after its signed
  manifest checks out: a trusted signature, the file's size and SHA-256, a
  known format, and its text roots computed by the app itself
  (`integrity.rs`, `text_tree.rs`, `pins.rs`; the public spec is
  `bible-nav-modules/docs/integrity-spec.md`). The bundled texts are pinned
  to the exact text they must hold. *Why: preservation; a damaged or
  altered copy must be refused, not shown.*
- **Read-only, always.** Modules are opened read-only and immutable
  (`?immutable=1&mode=ro`), so they work from read-only media.
- **Bind every SQL parameter**, and quote search words before they reach
  FTS5, so nothing typed is ever read as query syntax.
- **No English in Rust.** Problems and errors go to the page as message
  keys with values (`problem.rs`: `{key, values, detail}`); the page
  translates them. `detail` is technical English shown small, never the
  message itself.
- **Derived data is never trusted for text.** Search indexes (spec:
  [search-index.md](search-index.md)) only say which verses to read; the
  verses themselves are always read back from the signed module. Indexes
  live in the app's cache, or only in memory for a portable copy.
- **Keep it small.** Every dependency is weighed against its cost in binary
  size, and measured. Explain anything non-obvious in Rust (ownership,
  traits, Tauri state) in a short comment: not every contributor knows Rust
  well.
- Run `cargo clippy --all-targets` (clean) and `cargo test`; also
  `cargo test --release`, which proves a release build opens the bundled
  modules and ignores development keys.

## Rules for the page

- **Services hold state and logic; components draw.** Services live in
  `src/lib/services/` (`*.svelte.ts` when they use runes) and are testable
  without a page. Components in `src/lib/components/` stay thin.
- **The page never reads modules itself.** `module-db-service.svelte.ts`
  wraps the commands with `invoke`; nothing else calls them for module data.
- **One reading pane, one `BibleTextService`.** It owns the loaded
  chapters or list, the verse at the top, the search box and its
  suggestions. Each search tab (`search-tabs.svelte.ts`) keeps its own main
  pane and parallel pane (`parallel-pane.svelte.ts`), and hidden tabs stay
  mounted so each keeps its place.
- **Load by chapter, never the whole Bible.** Reading loads whole chapters
  around the place and drops far ones; lists (searches, reference ranges)
  load pages of verses around a point. Correct the scroll position by hand
  when text above changes (`overflow-anchor: none`).
- **Events bubble up; parents own what opens.** A footnote marker, a
  lexicon chip or a word doesn't open tabs itself: it sends a bubbling
  event (`footnote-events.ts`, `lexicon-search.ts`) or calls a callback,
  and the search view, which owns the panes and tabs, decides.
- **Find elements within their pane.** The same verse can be on screen
  once per pane, so look it up inside the pane, never with
  `document.getElementById`.
- **Render text exactly.** A verse's content (`children`) is joined piece
  by piece with no spacing logic; the visible text must equal the module's
  `raw` (`verse-rendering.test.ts` checks real verses). Never
  Unicode-normalize Hebrew, even for display: it can reorder the marks.
- **Nothing about what someone reads is saved.** Recent places and the
  return place live in memory for this run only. Settings may be saved;
  reading history may not.
- Run `npm run check`, `npm run lint` and `npm test` before finishing.

## Modules

- Modules live in a visible folder (by default `Documents/BibleNav`), meant
  to be copied and shared; a `modules` folder beside the app is used
  instead for a portable copy, and nothing is then written to the computer.
- File names carry the version (`eng_kjv-1.2.0.db`), with
  `.manifest.json` and `.manifest.sig` beside each. Older versions are never
  deleted by the app.
- The format is shared with `bible-nav-modules`: change it on both sides
  together, never one.
- Release builds trust only the maintainer's keys (`keys.rs`, kept in one
  place so a fork can use its own).

## Original-language words

Words of the Greek (and later Hebrew) text carry a Strong's number, a
dictionary form (lemma) and a grammar code. The page draws them as
`span.word` with `data-strong`, `data-lemma` and `data-morph`; one click
listener per search view handles every word. Searching them goes through
the app-built index ([search-index.md](search-index.md)).
