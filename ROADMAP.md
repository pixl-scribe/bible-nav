# Roadmap

What's planned for Bible Nav and its modules. There are no promised
dates: text accuracy comes before speed of delivery. See
[GOALS.md](GOALS.md) for the project's goals.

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
- **Select verses and print them.**
- **More modules**: the Geneva Bible (1599).
- **Search the KJV by Strong's number**, to see every English word the KJV
  uses for a Greek or Hebrew word.
- **More word searches**: words from the same root, and words with the same
  grammar.
- **Translations checked by native speakers:** German, Spanish, French,
  Russian, Japanese, Korean and Simplified Chinese have AI-drafted
  translations, offered only in development builds until someone who
  reads the Bible in that language has checked them. How to help:
  [docs/translating.md](docs/translating.md). Once the guide is on the main
  branch, the Language page in Settings gets a short note linking to it.
- **A privacy-oriented portable edition** for a thumb drive that runs
  without installing and leaves nothing on the computer.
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

## Recently done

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
