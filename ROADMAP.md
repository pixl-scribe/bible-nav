# Roadmap

What's planned for Bible Nav and its modules. There are no promised
dates: text accuracy comes before speed of delivery. See
[GOALS.md](GOALS.md) for the project's goals.

## Now

- **Bible Nav for AI assistants, without the window** (goal 11): a small
  program of its own, `bible-nav-mcp`, that AI assistants can use through
  MCP to read passages, compare translations, search, and look up Greek and
  Hebrew words, always quoting the exact text of a verified module with
  its reference, module, version and licence. Read-only and stateless,
  offline, and tested with an assistant that runs on the computer itself.
  First, the part of the app that opens, checks and reads modules becomes
  a library of its own, and reading references such as "John 3:16" moves
  into it from the page, so both the app and the new program can use
  them. With it, a short guide for assistants on quoting Scripture
  faithfully. See "Layers and interfaces" in
  [docs/architecture.md](docs/architecture.md).

## Later

- **Test on Windows and macOS** before the first public release of the
  app, especially the app's own title bar (Windows and macOS each handle
  a window without the system's frame in their own way); Settings already
  offers the system title bar as a fallback.
- **The Masoretic Hebrew Old Testament** (the Westminster Leningrad
  Codex), with dictionary forms and grammar for every word, in its own
  Hebrew verse numbering, mapped to the KJV's for reading side by side.
- **Select verses and copy them** with their reference, keeping italics
  and the divine name, ready to paste into a word processor for preparing
  Bible study lessons.
- **A website** at biblenav.org, telling how to download Bible Nav and how
  to check a copy.
- **Let AI assistants control the app** (goal 11), so a reader can say
  "go to Psalm 23" or "show the Greek beside this" and see it happen: a
  help for readers who can't use a mouse or keyboard. Each thing a reader
  can do becomes one action that its button, its shortcut and an
  assistant all use. Off until the reader turns it on in Settings, and
  open only to programs on the same computer. An assistant may also open
  the app when it's closed, at a place or a search, and then control it
  (the maintainer's choice): so the assistant starts one program,
  `bible-nav-mcp`, which always answers the headless tools and, when the
  reader has allowed it, starts the app or reaches the open one and
  passes it the actions, handing it a fresh secret at start. The first
  step can be just "open the app here", before tools that read what's on
  screen.
- **Select verses and print them.**
- **More modules**: the Geneva Bible (1599).
- **Search the KJV by Strong's number**, to see every English word the KJV
  uses for a Greek or Hebrew word.
- **More word searches**: words from the same root, and a word with a
  given grammar, such as every use of μαρτυρέω in the third person
  singular (for assistants too).
- **Translations checked by native speakers:** German, Spanish, French,
  Russian, Japanese, Korean and Simplified Chinese have AI-drafted
  translations, offered only in development builds until someone who
  reads the Bible in that language has checked them. How to help:
  [docs/translating.md](docs/translating.md). Once the guide is on the main
  branch, the Language page in Settings gets a short note linking to it.
- **A privacy-oriented portable edition** for a thumb drive that runs
  without installing and leaves nothing on the computer.
- **Bible Nav on Omarchy and Hyprland:** install Omarchy, try the app
  under Hyprland's tiling window manager, and learn Quickshell, the
  toolkit for Hyprland desktop widgets, to build a Bible Nav widget (for
  example, quick look-up of a verse) on the same verified core as the
  app and the program for AI assistants.
- **Evaluate Dioxus**, a Rust interface framework, on an experimental
  branch: the reading pane rebuilt with real English, Greek and Hebrew
  text, and compared with today's app on memory, start-up time,
  scrolling on low-end hardware, download size, and how Hebrew and Greek
  are displayed. A move would be planned only if the results clearly
  favour it.
- **Thayer's Greek-English Lexicon of the New Testament** (1889), keyed
  to Strong's numbers: the standard New Testament lexicon of the KJV and
  Textus Receptus tradition, fuller than the Middle Liddell on New
  Testament words and meanings. No electronic edition found so far has a
  known, checked source: the copies online are unproofread OCR, partial,
  or may not be copied. First find (or make, by proofreading against the
  printed edition) a transcription with a clear chain of custody and a
  free licence; then convert, check and sign it like the other lexicons.
- **The next Liddell and Scott release:** remove ten entries that the
  Perseus text has twice (ψεύδω, ὑγιαίνω, τρύχω, δυώδεκα, δρῦς,
  κειμήλιον, πλάθω, θυώδης, ψιλόω and Σκυθίζω). Each is printed once
  in the 1889 edition, and each pair has been checked against the
  print to choose the copy to keep. This changes the entries, so it
  will be a new major version, with the Strong's mapping published
  again.
- **Cross-references from John Brown of Haddington's Self-Interpreting
  Bible**, as a module to open beside the KJV: the references printed in
  its margin, verse by verse. The starting point is a
  [transcription with page scans](https://github.com/3stacks/self-interpreting-bible)
  of the four-volume "New Self-Interpreting Bible Library", a later
  American edition whose title page says its references were "edited and
  revised" by James W. Lee. First find its date, and compare it with an
  earlier printing to learn which references are Brown's own. The
  transcription was made with AI and OCR and states no licence, so also
  settle its terms of use, check that every reference names a real verse,
  and compare the references with the page scans before signing. Only the
  cross-references are planned, not the commentary, much of which is by
  later editors.

## Known problems

Problems found and not yet fixed. Some are fixed with the work above; the
rest a few at a time (see "Reviews and known problems" in
[docs/architecture.md](docs/architecture.md)).

- **A Brown-Driver-Briggs reference can open the wrong verse.** BDB numbers
  verses as Hebrew Bibles do, so in 27 books, where the numbering differs
  from the KJV's, a reference opens the verse with BDB's number in the
  KJV: "Psalm 63:6" opens KJV 63:6, where BDB means 63:5. Fixed by the
  map between the two numberings planned with the Masoretic text; to be
  fixed before the first public release.
- **Greek words can't be opened from the keyboard,** only with a click,
  so their menu (search, look up) isn't reachable without a mouse. It
  also matters for controlling the app by voice.
- **A few hover hints use the browser's own tooltip** (some lexicon marks,
  the NT/OT badge in Bible menus, the parallel tabs), which is slow and
  not shown on keyboard focus, instead of the app's tooltip.
- **There are no automated tests of the running app's page,** only of its
  parts, and the planned checklist for testing scrolling by hand isn't
  written yet.
- **Dependencies:** SvelteKit 3, a major version, is to be done as work of
  its own.
- **Module data:** Brown-Driver-Briggs has 149 pieces of Hebrew lost in its
  source, to be restored from the 1906 printing (a BDB 1.1.0); the ten
  duplicate Liddell and Scott entries are planned above.
- **Code:** two test helpers do the same job.

## Recently done

- Small windows (goal 8): every screen works in a window as small as a
  quarter of the screen, for tiling window managers, old laptops and
  readers who zoom, with one narrow breakpoint (900px) for the whole
  app. Below it the reference picker goes one step at a time, the main
  and parallel texts share one space as tabs, Settings and Modules fill
  the window, and the title bar and search row give their room to the
  text. Along the way, a jump back when scrolling through runs of short
  chapters (Psalms) was fixed, and every border now uses one colour.
- The Rust code reorganised by feature: the core, which knows nothing of
  Tauri, apart from the app's commands, ready to become a library for the
  planned MCP server; the module queries split by job.
- Tauri updated to 2.13, with newer GTK libraries for Linux, which closes
  an open security alert and eight advisories; the app is a little
  smaller too.
- [Page scans of the 1894 printing](https://github.com/pixl-scribe/bible-nav-modules/releases/tag/sources-grc_scrivener)
  behind the Textus Receptus published, with those of Scrivener's 1882
  parallel edition, so anyone can check the text and its corrections
  against the printed page.
- Strong's Hebrew and Greek dictionaries bundled with the app and pinned,
  so a word clicked in the KJV or the Greek text always has a dictionary
  to open, with no download.
- A new look: a flat, quiet interface around a page that reads like an
  early printed Bible (see the [style guide](docs/style-guide.md)). Night,
  Day and Paper themes; EB Garamond text with versals, small capitals and
  book titles at chapter starts (a large chapter number for Greek); a
  search bar spanning the whole search; a Parallel button that shows and
  hides the parallel pane; tab rows that stay on one line, with a menu on
  every tab; the app's own title bar and the new logo and app icon; and
  Settings as a dialog, with reading font, text size, line spacing, red
  letters and the interface language.
- Scrivener's Textus Receptus (1894) bundled with the app and pinned, with
  every word's dictionary form, Strong's number and grammar.
- Liddell and Scott 2.0.0: words of the Textus Receptus find their
  entries even where Liddell and Scott spell them differently, define them
  inside another entry, or give the meaning of a name, each link reviewed
  by hand; and nine headwords misspelled in the Perseus text, corrected
  against the 1889 printing.
- A Strong's to Liddell and Scott table for other developers, published
  with the release: every Strong's Greek number with its Middle Liddell
  entries (Perseus ids, not the full LSJ's), how each word and entry
  relate, and why a number has none. MIT-0.
- Search the Greek text by typing a word, in Greek or Latin letters
  ("logos"), to find every form of it; or by exact spelling (`exact:`) or
  Strong's number. The results say in plain words what was searched for.
- Click a Greek word to search every form of it, search that exact word,
  or look it up; tooltips give its dictionary form, meaning, and grammar
  in plain words.
- "Show in context" from search results, and searches started from
  lexicon entries.
- Lexicons: Strong's Hebrew and Greek, the Intermediate Liddell and Scott,
  and Brown-Driver-Briggs.
- Signed modules, checked before use: the KJV bundled with the app, and
  the Literal Standard Version and Webster's Bible (1833) to download.
