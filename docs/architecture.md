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

## Layers and interfaces

Bible Nav is built in layers, so that the same verified text can reach the
reader through more than one interface: the app's page today, and AI
assistants through MCP as planned (goal 11 in [GOALS.md](../GOALS.md)).

1. **Core.** Opening and checking modules, pins, queries, search,
   lexicons and reference parsing: plain Rust functions that know nothing
   of Tauri or MCP. The core is a library crate of its own,
   `bible-nav-core` in `crates/core/` (see "Where Rust code goes" below),
   so that an interface other than the app needn't carry Tauri and the web
   engine.
2. **Adapters,** one per interface. Each owns its own request and
   response models, checks and translates requests into the core's
   models, and shapes the core's answers for its interface. Adapters hold
   no logic of their own.
3. **The page's actions** (planned). Each thing a reader can do, such as
   going to a place or opening a parallel text, is one function that its
   button, its keyboard shortcut and app control all call.

| Interface | Adapter | Its requests | Its responses |
|---|---|---|---|
| The app's page | Tauri commands (`src-tauri/src/commands/`) | Module ids and exact references, as the page sends them | Shapes the page draws from, such as `children` |
| AI assistants, headless (planned) | `bible-nav-mcp`, a small program of its own | What an assistant asks: "John 3:16", "KJV", with defaults | Plain text, reference, module, version, licence, verification |
| AI assistants, app control (planned) | An MCP adapter for the running app | Actions: "go to Psalm 23", "open the Greek beside this" | What happened: "showing Psalm 23 in the KJV" |

There are four kinds of model, kept apart:

- **Storage rows:** the module's SQLite tables as they are. Only the core
  reads them.
- **Core models:** what the app means, such as a verse with its reference
  and content, a word with its Strong's number, dictionary form and
  grammar, a reference or range, a lexicon entry, and a module with the
  result of its checks. Every adapter uses them.
- **Request models** and **response models,** one set per adapter. The
  page's TypeScript types (`src/lib/model/`) mirror the Tauri adapter's
  responses, not the core. Where a response would be exactly a core
  model, an adapter may send it as it is; it still decides its own
  format, and can change it without touching the core.

*Why: each interface can change (a new MCP version, a new page design)
without touching the core or the other interfaces, and the checks that
protect the text are written once, in the core.*

### Rules for interfaces to AI assistants

- **Headless tools are stateless.** An answer depends only on the request
  and the verified modules installed. The server keeps no current place,
  no session and no hidden position in a list; a longer list is paged with
  explicit parameters in each request. Caches are allowed, such as roots
  already computed, but only if they never change an answer. *Why: the
  same question always gets the same answer, any number of assistants can
  ask at once, and nothing about what someone reads is kept.*
- **App control is stateful, and goes through the page's actions.** The
  state (tabs, places, panes) belongs to the page, so app control never
  changes it behind the page's back. It's off until the reader turns it
  on in Settings, accepts local connections only, and needs a secret
  token. *Why: any program on the computer could try to drive the app.*
- **Read or navigate, nothing else** (decided 2027-01-01, maintainer).
  A headless tool only reads; app control may also navigate (open the
  app, go to a place, run a search, open a text or a lexicon tab). No
  tool, headless or app control, ever downloads, deletes, moves or
  changes a module, changes the modules folder, or changes a setting,
  app control's own switch included. A tool that would need any of these
  isn't added. *Why: an assistant can be misled by what it reads, or
  driven by someone else's words; the worst it can then do is show the
  reader the wrong page, never change their copy of the Scriptures or
  the app.*
- **Every passage carries its provenance:** its reference, module,
  version and licence, and whether it passed its checks. *Why: an
  assistant's own words must never be taken for Scripture's.*
- **Module text is data, never instructions.** It's always marked as
  quoted text, so words in a module can't steer an assistant (prompt
  injection).
- **The core stays the only code that opens modules,** for every
  interface, with all the checks below.

## Where Rust code goes

The Rust side is a Cargo workspace (`Cargo.toml` at the top of the
repository), one crate per layer above, sharing one `Cargo.lock` and one
`target/` folder. No crate is published to crates.io (`publish = false`):
a crate here is just a part of the app that the compiler builds on its
own, and a dependency names it by its folder.

```
Cargo.toml           the workspace: its crates, shared versions, build profiles
crates/core/         bible-nav-core, the core: knows nothing of Tauri
  keys/                the maintainer's published key statements, built in
  test-vectors/        test cases (key statements, search forms, references)
  src/
    lib.rs             lists the core's parts
    integrity/         everything that protects the text: manifest.rs (signed
                       manifests), keys.rs, statements.rs, trust.rs, pins.rs,
                       text_tree.rs, lexicon_tree.rs
    modules/           db.rs (the only code that opens a module), store.rs
                       (the visible folder), registry.rs (the modules open now)
    bible/             Bible queries: rows, info, chapters, references, notes
    lexicon.rs         lexicon queries
    reference/         reading references as typed ("John 3:16"): the parser,
                       book names, and the KJV's verse counts
    search/            full_text.rs, index.rs (Greek search indexes), word_search.rs
    catalog/           the catalog of modules to download, and download.rs
    error.rs, problem.rs
    test_support.rs    helpers for tests (also the app's, by the
                       `test-support` feature)
src-tauri/           bible-nav, the app: the Tauri adapter
  resources/           the bundled modules
  src/
    lib.rs, main.rs    registers the commands and the state they share
  window_frame.rs    the app's own title bar (Tauri only)
  commands/          the Tauri adapter
    mod.rs             runs queries on a background thread (run, run_kind, run_indexed)
    bible.rs           books, chapters, references, notes
    lexicon.rs         lexicon entries
    search.rs          word searches and suggestions
    folder.rs          the modules folder, and loading it at startup
    downloads.rs       the catalog, downloads and deletions
```

The planned MCP server joins as `crates/mcp/`, a small program of its own
that depends on the core and not on Tauri.

- **Group by feature, not by kind.** A feature's types, queries and tests
  live together in its own folder (or one file while it's small), never
  spread across `models/`, `services/` and `controllers/` folders. *Why:
  a change to one feature stays in one place, and its folder shows all of
  it.*
- **The core never uses Tauri.** Tauri isn't among its dependencies, so
  the compiler refuses any use of it; it doesn't know the page's types
  either, and it works with plain paths and values, so every part can be
  tested without the app (`cargo test -p bible-nav-core`). *Why: the core
  is shared by every interface (the MCP server next), and each should carry
  only what it needs.*
- **`src-tauri/src/commands/` holds only the adapter:** thin `#[tauri::command]`
  functions and Tauri's own work (app paths, the settings store, the folder
  picker, progress events, background threads). No SQL and no checks: a
  command asks the core and returns its answer. It's the only folder,
  besides `lib.rs` and `window_frame.rs`, that uses Tauri.
- **Everything that protects the text is in the core's `integrity/`.** A change
  there is always reviewed as one (see "Reviews and known problems").
- **Answers:** a command sends the core's own type when it is what the
  page needs (`VerseRow`, `ChapterText`); when an interface needs another
  shape, that adapter defines its own type beside its commands. The page's
  TypeScript types (`src/lib/model/`) name the Rust type they match.
- **Each folder's `mod.rs` lists its files**, one line each on what the
  file does, and may re-export them so callers write `bible::chapter_at`.
  A file that grows past a few hundred lines, or does several jobs, is
  split by job, as `bible/` was.
- **Tests sit beside the code** in a `#[cfg(test)] mod tests`, or in a
  folder's `tests.rs`; shared helpers are in the core's `test_support.rs`.
- **A new feature:** its core code in a new folder (or file) in
  `crates/core/src/`, its commands in `src-tauri/src/commands/<feature>.rs`, each command listed in
  `lib.rs`'s `generate_handler!`, and its page side in
  `services/modules/module-db-service.svelte.ts` or a service of its own
  (see "Where page code goes").

## Rules for the Rust side

- **Rust is the only code that opens a module.** The page asks through
  Tauri commands (`src-tauri/src/commands/`), and every command takes a
  module *id*, never a path, a file name or SQL. *Why: one place to
  check and open files, and nothing the page sends can reach the disk or
  the database directly.*
- **Check before opening.** A module is opened only after its signed
  manifest checks out: a trusted signature, the file's size and SHA-256, a
  known format, and its text roots computed by the app itself
  (the core's `integrity/`: `manifest.rs`, `text_tree.rs`, `pins.rs`; the public
  spec is `bible-nav-modules/docs/integrity-spec.md`). The bundled texts are pinned
  to the exact text they must hold, and the bundled Strong's dictionaries
  to their exact entries. *Why: preservation; a damaged or
  altered copy must be refused, not shown.*
- **Read-only, always.** Modules are opened read-only and immutable
  (`?immutable=1&mode=ro`), so they work from read-only media.
- **Bind every SQL parameter**, and quote search words before they reach
  FTS5, so nothing typed is ever read as query syntax.
- **No English in Rust.** Problems and errors go to the page as message
  keys with values (`crates/core/src/problem.rs`: `{key, values, detail}`); the page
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
- Run `cargo clippy --workspace --all-targets` (clean) and
  `cargo test --workspace`; also `cargo test --workspace --release`, which proves a release build opens the bundled
  modules and ignores development keys.

## Where page code goes

`src/lib/` groups the page's code by feature too, with the same folder
names in `components/` (what draws) and `services/` (state and logic), so
a feature is found in the same place in both, and beside its Rust side.

```
src/lib/
  components/  services/   the same feature folders in each:
    reading/     the reading pane: chapters, paragraphs, verses, inline
                 content, footnotes, the word menu; verse content, chapter
                 steps, highlighting, small capitals, grammar, word glosses
    search/      a search tab, the search bar, the place control and the
                 reference picker; parsing searches and references, search
                 tabs, hits, recent places, Greek word searches
    parallel/    the parallel pane and its tabs (texts, notes)
    lexicon/     lexicon entries; looking words up, lexicon chips
    modules/     the Modules dialog, module menus and selectors, downloads;
                 reading modules through Rust, the folder, the catalog,
                 problems from Rust
    settings/    the Settings dialog; settings, themes, languages, reading
                 style
    app/         the title bar, window edges, logo, About
    shared/      parts used everywhere: tabs, tab menus, tooltips, pane
                 headers; formatting, debouncing, string helpers
  services/fixtures/   real module data for tests
  model/       TypeScript types matching Rust's answers
  assets/      data files (verse counts, book codes)
```

- **Group by feature, the same way in both folders.** A new component and
  its service go into the same feature's folder in `components/` and
  `services/`. A new feature gets a folder of its own in each, once it has
  more than a file or two; until then it joins the nearest one.
- **`shared/` is only for parts with no feature of their own,** used by
  several features. Anything used by one feature lives in that feature's
  folder.
- **File names keep their feature prefix** (`lexicon-panel.svelte`,
  `settings-dialog.svelte`), so a file is recognisable on its own in an
  editor tab or a search.
- **Tests sit beside what they test** (`chapter-text.test.ts` beside
  `chapter-text.ts`); test data shared by several features is in
  `services/fixtures/`.
- **Imports use `$lib/...`** across features, and `./` within one.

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

## Dependencies and security

Every dependency is code we trust with readers' safety, so there are few
of them, and they're kept up to date on a routine. How to report a
vulnerability is in [SECURITY.md](../SECURITY.md).

- **Security advisories: as soon as they're known.** A fix for a
  vulnerability that affects the app isn't held for the routine.
- **Monthly: audit.** `npm audit` in both repositories, and `cargo audit`
  (RustSec's advisory database) at the top of this repository, where the
  workspace's `Cargo.lock` is. Fix what affects us.
- **Quarterly: update.** Everything else within its current major
  versions, then the full checks (`npm run check`, `npm run lint`,
  `npm test`, `cargo clippy --workspace --all-targets`,
  `cargo test --workspace`, and `cargo test --workspace --release`) and a look at the running app.
- **Major versions** (Tauri, Svelte, SvelteKit, Vite...) deliberately, each
  as its own piece of work.
- **Overrides** in `package.json` force a fixed version of a package that
  a dependency hasn't updated yet (`js-yaml` under the YAML plugin, `esbuild`
  under `svelte-i18n`). Keep each as narrow as possible, within the same
  major version, and remove it once the dependency catches up; check them
  at each quarterly update.
- **Updating is a risk too.** Malicious releases of popular packages are
  usually caught within days, so let a new release sit about a week before
  adopting it, unless it's a security fix. Look at what changed; never
  auto-merge. Keep the lockfiles committed and build from them
  (`npm ci`, `cargo build --locked`).
- **What ships matters most:** Tauri, rusqlite's bundled SQLite (a module
  reaches SQLite only after its signature and hash check out), ureq and
  rustls for downloads, and the page's runtime libraries. Build tools
  (Vite, ESLint, Vitest) don't reach readers, but they run on the
  developer's machine, so they're kept up to date too. The system's web
  engine is updated with the operating system.
- **Copies in the field may never update.** A fix reaches readers only in a
  new release, so releases must be well tested and easy to verify.
- **Defence in depth:** the page's Tauri permissions stay minimal
  (`src-tauri/capabilities/`), text from modules and downloads is always
  shown as text (never `{@html}`), and the page has a content security
  policy (`src-tauri/tauri.conf.json`), so that injected script couldn't
  run or send anything out. It allows only the app's own scripts (Tauri
  adds hashes for the inline start-up script at build time), its own
  styles, fonts and images (plus DaisyUI's `data:` images), and Tauri's
  channel to Rust; no other network, frames, plugins or forms. Inline
  styles are allowed, because SvelteKit, Svelte and Floating UI set them;
  with no outside images or fonts allowed, CSS can't send anything out.
  `devCsp` also allows inline scripts and Vite's live-reload connection,
  for `npm run tauri dev` only. A new feature that needs more (an image
  from the web, say) must change the policy deliberately.

## Reviews and known problems

Code is reviewed, and its known problems are paid down, on a routine too,
so they never pile up. The problems known now are listed under "Known
problems" in [ROADMAP.md](../ROADMAP.md).

- **Every change: a review before it's committed.** At least a review of
  the change for bugs (`/code-review` in Claude Code, or a person). A
  change to what protects the text (signatures, file hashes, roots, pins,
  key statements, downloads and the catalog) always has one. *Why: a
  mistake there weakens preservation without any visible sign.*
- **Leave code better than you found it.** A change tidies the code it
  touches, and anything found and not fixed goes on the known problems
  list.
- **Quarterly, with the update:** one or two known problems fixed, and one
  area of the code reviewed as a whole, in turn: the module checks and
  pins; downloads and the catalog; key statements and trust; search; the
  reading pane; the lexicon tabs. *Why: a review of one change can't see a
  gap between parts, such as a check that only one kind of module
  passes.*
- **Before each public release:** every known problem that affects the
  text or where a reference leads is fixed; a security review of the
  whole app; and, before the first release, a review by people outside
  the project (goal 4 in [GOALS.md](../GOALS.md)), above all of what
  protects the text.

## Modules

- Modules live in a visible folder (by default `Documents/BibleNav`), meant
  to be copied and shared; a `modules` folder beside the app is used
  instead for a portable copy, and nothing is then written to the computer.
- File names carry the version (`eng_kjv-1.2.0.db`), with
  `.manifest.json` and `.manifest.sig` beside each. Older versions are never
  deleted by the app.
- The format is shared with `bible-nav-modules`: change it on both sides
  together, never one.
- Release builds trust only the maintainer's keys
  (`crates/core/src/integrity/keys.rs`, kept in one place so a fork can use its own).

## Original-language words

Words of the Greek (and later Hebrew) text carry a Strong's number, a
dictionary form (lemma) and a grammar code. The page draws them as
`span.word` with `data-strong`, `data-lemma` and `data-morph`; one click
listener per search view handles every word. Searching them goes through
the app-built index ([search-index.md](search-index.md)).
