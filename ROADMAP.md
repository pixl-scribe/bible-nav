# Roadmap

What's planned for Bible Nav and its modules. There are no promised
dates: text accuracy comes before speed of delivery. See
[GOALS.md](GOALS.md) for the project's goals.

## Now

- **A new look:** a flat, quiet interface around a page that reads like an
  early printed Bible. See the [style guide](docs/style-guide.md). Done
  so far: Night, Day and Paper themes; EB Garamond text with versals,
  small capitals and book titles at chapter starts (a large chapter
  number for Greek); a search bar spanning the whole search; a Parallel
  button that shows and hides the parallel pane, with a list of texts to
  open when it's empty; tab rows that stay on one line and page through
  their tabs; and a menu on every tab (Close, Close others, Close tabs to
  the right); the app's own title bar (with the system's as an option)
  and the new logo; and Settings as a dialog, with a choice of reading
  font, text size and line spacing, red letters on or off (off by
  default), and the interface language following the computer's; and an
  app icon from the new logo.
- **Bundle Strong's Hebrew and Greek dictionaries with the app**, so a
  word clicked in the KJV or the Greek text always has a dictionary to
  open, with no download.

## Next

- **Release the Greek Textus Receptus** (Scrivener's 1894 edition), with a
  dictionary form and grammar for every word, checked against scans of the
  printed edition. It will be signed, pinned and bundled with the app,
  with the page scans published alongside as source documentation.
- **Liddell and Scott 2.0.0**, so a word of the Textus Receptus finds its
  entry even where Liddell and Scott spell it differently, define it
  inside another entry, or give the meaning of a name. Each such link was
  reviewed by hand. Also in this release: misspelled headwords and
  duplicate entries in the Perseus text, corrected against the 1889
  printing.
- **A Strong's to Liddell and Scott mapping** for other developers,
  published with each Liddell and Scott release: Strong's Greek numbers to
  the Intermediate Liddell and Scott's Perseus entry ids (text
  1999.04.0058, not the full LSJ). It is a plain table generated from the
  signed module. Each row says how the word and entry relate (the same
  word, another spelling, defined inside the entry, a word from the same
  root, a crasis, or a name's meaning), and whether it was reviewed by
  hand or matched automatically by headword. Numbers with no entry are
  listed too, with the reason. Released under MIT-0, with credit to
  Perseus and STEPBible, and offered to other Bible software projects.

## Later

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

## Recently done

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
