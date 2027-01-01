# UI style guide

How Bible Nav looks, reads and behaves. Each rule has its reason; when a
case isn't covered, follow the reason. Bible Nav is for elders and serious
Bible students, most without training in Greek or Hebrew
([GOALS.md](../GOALS.md), goal 9): clear and calm beats clever.

For a new screen or a large change, agree a mockup with the maintainer
before building it.

**The look (decided 2026-12-05).** A flat, sharp-edged, quiet interface
around a page that looks like an early printed Bible: square corners, thin
rules instead of boxes and shadows, one colour used sparingly, and a serif
text with versals at chapter starts.

## Colour and theme

- **Three themes, each with one primary colour,** set as our own DaisyUI
  themes so components use their tokens (`primary`, `base-100`/`200`/`300`,
  `base-content`), never fixed colours:

  | Theme | Page | Text | Primary |
  |---|---|---|---|
  | Night | `#1a1b26` | `#a9b1d6` (headings `#c0caf5`) | green `#9ece6a` |
  | Day | `#f4f5f8` | `#343b58` | blue `#2e5fb8` |
  | Paper | `#f3ecdc` | `#2a241c` | burgundy `#9b2c1f` |

  Night's colours follow the Tokyo Night palette (MIT). Secondary text
  (labels, counts, verse numbers) is a muted shade that still meets 4.5:1.
  The themes are in `src/app.css`; their extra shades (`--bn-border`,
  `--bn-strong`, `--bn-muted`) sit beside DaisyUI's tokens.
- **Settings offer System, Night, Day and Paper.** System, the default,
  is Day, or Night when the computer prefers dark, and follows it as it
  changes; a saved theme the app no longer has counts as System.
- **Primary is for controls and the book's ornaments, never plain text.**
  Buttons, +, the chapter arrows and the open-tab marker use it, and so do
  the versals and the logo's B. *Why: readers learn that the one
  colour means "act here"; the ornaments are large and plainly not
  buttons.*
- **Links within text are quiet:** the text's own muted colour with a
  faint underline (the border colour, 1px, about 4px below the letters)
  that turns the text colour on hover and keyboard focus. Verse labels
  ("Gen 5:29", "Show in context") and footnote letters work this way.
  *Why: a list of results would otherwise be full of colour competing with
  the text.*
- **Search matches** have a subtle lighter background (on Night `#292e42`)
  and slightly brighter text: no primary, no underline.
- **Flat and square:** no rounded corners, shadows or gradients. Areas are
  divided by 1px rules; a selected tab or item is shown by the page colour
  or a thin primary bar, not by a raised box. Every rule and border is
  one colour, each theme's `--bn-border` (Tailwind's `border-rule` and
  `bg-rule`), never a shade of its own.

## Type and text

- **Two families, plus versals,** all under the SIL Open Font License and
  bundled as the designers' own web font files:
  - **EB Garamond** for module text (the default), with its true italic
    for the KJV's added words and real small capitals for LORD (`nd`);
  - **IBM Plex Sans** for everything else: the interface, verse numbers
    and labels, always with lining, equal-width figures
    (`font-variant-numeric: lining-nums tabular-nums`). Readers may choose
    it for module text too (a Settings option), where it is scaled to
    77.5% so its small letters match EB Garamond's and a text size looks
    the same in either font (`IBM Plex Sans Reading` in `app.css`);
  - **Grenze Gotisch** for versals.
- **The reading text** is a centered column at the width chosen in Settings
  (`textMaxWidths`, always counted in EB Garamond's `ch` so the column
  doesn't move when the font changes: `readingColumnWidth`), ragged at the line end (never justified), 24px with a
  line height of 1.2, close to a printed Bible's (Garamond's small x-height
  needs the size; Settings offer 20 to 28px and close, normal or open
  line spacing, set as CSS variables by `reading-style.ts`). Greek is
  set at the same size, with 0.05 more line height so the accents have
  room; each reading pane carries its Bible's language in `lang` for
  this. Verse numbers and labels are 14px. The parallel pane uses the same sizes as the
  main pane (`reading-text` in `app.css`).
- **A chapter opens like a printed Bible,** grouped by paragraph or by
  verse: where a book begins, its title
  as the module prints it ("The First Book of Moses, called Genesis"),
  centred in small capitals with a rule below; then a small spaced label
  ("GENESIS 2") above every chapter, in place of verse 1's number; a versal
  in the primary colour spanning about three lines, and the rest of the
  first line in small capitals (the whole line, whatever the width, rather
  than a fixed number of words). The versal is drawn from the text's own
  first letter (CSS `initial-letter`, or `::first-letter`), so copying,
  searching and screen readers still get the verse exactly. Versals are
  for Latin-script Bibles; Greek and Hebrew texts show the chapter's
  number instead, two lines tall in the primary colour (drawn by CSS, so
  not part of the text either).
- **Greek and Hebrew** use their bundled fonts, which `app.css` applies by
  Unicode range, so don't set fonts on them: Ezra SIL for Hebrew, and
  Gentium Book for Greek, upright and made for Greek (EB Garamond's Greek
  leans like handwriting). Mark original-language text with `lang` (and `dir="rtl"` for
  Hebrew).
- **Right to left:** use logical properties and Tailwind's `rtl:`
  variants (`ps-`, `pe-`, `text-start`), never left/right, so the layout
  turns around for right-to-left text and languages.
- Never retype pointed Hebrew or accented Greek by hand in code or tests:
  take it from the source, or build it from code points.

## Words on screen

- **Plain words.** Say what something does ("Every form of this word",
  "Show in context"), not its technical name (lemma, lexeme, inflected).
  Where a technical term can't be avoided, explain it in a tooltip.
- **Every string goes through i18n:** see "Translation (i18n)" below.
- **Show what a choice will do.** Suggestions and menu items show what they
  open, with a count ("Book · Job · 42 chapters", "Every form · λόγος ·
  316 verses"), and examples come from the word clicked.
- **Never offer an empty result.** A search or link that would find
  nothing isn't offered (the lexicon's "Every form in the TR" chip appears
  only when the TR has the word).
- Use typographic quotes and apostrophes in sentences (“ ” ’).

## Translation (i18n)

**Every piece of text the app itself shows or speaks goes through the
translation files.** Bible Nav must work in any language
([GOALS.md](../GOALS.md), goal 6), so English written directly in code is a
bug, the same as a wrong word.

**This covers:**

- visible text: labels, buttons, menus, headings, messages, empty states;
- text read aloud or shown on hover or focus: `aria-label`, `placeholder`,
  `alt`, tooltips (`data-tip`);
- text built in services: summaries ("316 verses with every form of
  λόγος"), plain-language grammar ("verb · imperfect active indicative"),
  separators and joining words (" or ", " and ", " · "), and quotation
  marks;
- problems from Rust, which send message keys with values, never English
  sentences;
- numbers, sizes and dates, written with `Intl` (`format.ts`), never by
  hand.

**It doesn't cover:**

- module data: Bible text, book names, lexicon entries, module names and
  licences, shown as the module has them;
- what the reader typed;
- search syntax (`exact:`, `G3056`), which stays the same in every
  language so a shared search works everywhere;
- technical detail shown small under a translated message (`detail`),
  logs, and test strings.

**How:**

- Add a key to `src/locales/en-US.json`, named by area (`search.summary`,
  `word-menu.exact`), then run `npm run pseudolocale` to regenerate
  `en-XA`.
- Write whole sentences with placeholders (`"{count} verses with
  {words}"`), never sentences joined from pieces, because word order
  differs between languages.
- Use ICU plurals (`{count, plural, one {# verse} other {# verses}}`),
  never an added "s".

Adding a string means adding it to every translation too (the test
`src/locales/locales.test.ts` fails until each has it; an English copy is
fine until a translator replaces it). How translations are made and
checked: [translating.md](translating.md).

**Check:** run the app in the `en-XA` pseudo-locale. Every translated
string looks accented and lengthened, so any plain English on screen that
isn't module data was written directly in code.

## Layout

- **Every screen works in a small window** (decided 2026-12-30): fully
  usable at 640 × 480, with everything reachable, nothing cut off and no
  sideways scrolling; and still readable at the app's minimum size,
  480 × 360 (`minWidth`/`minHeight` in `tauri.conf.json`), where reading
  and searching work and complex screens may show less at once. *Why:
  tiling window managers (Hyprland, Windows Snap, GNOME and KDE) put the
  app in a half or a quarter of the screen beside a word processor or
  notes; half of an old 1366 × 768 laptop's screen is about 680px wide
  (goal 8); and a reader who zooms the interface gets the same narrow
  layout.* **One narrow breakpoint, 900px** (decided 2026-12-31): below
  it a screen with columns shows one at a time rather than shrinking
  them, and the whole app changes together. It's defined once, as
  `--breakpoint-narrow` in `app.css` (Tailwind's `max-narrow:` variant)
  and `narrowWindow` in `services/app/narrow-window.svelte.ts` for
  scripts; use those, never a width of a screen's own. Below it:
  - the reference picker fills the window and shows one step at a time
    (books, then chapters, then verses, with ‹ back beside the heading);
    900px is about the least its three columns need to show every book
    name and number (numbers over 99 a size smaller);
  - the main text and the parallel pane share one space: the main text
    becomes the first tab of the pane's tab row (no ×), and one text
    shows at a time, all keeping in step; closing a word's lexicon tab
    goes back to the text the word was clicked in;
  - Settings fills the window, with its sections as tabs across the top
    (a drop-down to be weighed if more sections come) and each setting's
    name above its choices, which wrap;
  - the Parallel button shows only its icon;
  - rows of controls wrap; screens the reader works in (the reference
    picker, Settings, Modules) fill the window, while messages (About,
    confirmations) stay centred cards, which already fit.

  Each narrow layout of a screen gets a mockup first, like any new
  screen. These sizes are CSS pixels: a desktop's text scaling zooms the
  whole page (WebKitGTK applies GTK's text-scaling-factor), so try
  screens at a scaled setting too.
- **The logo** is a blackletter B with a compass needle through it (the
  maintainer's design), a nod to the early printed Bibles the app exists
  to preserve (`app-logo.svelte`). The B is always the primary colour.
  The ornate version, with flourishes a shade off the page colour
  (`--bn-logo-flourish`: lighter on Night, darker on Day and Paper), is
  for larger places: the About dialog and the website. The plain B is
  for small ones, such as the title bar.
  The app icon is the logo in the Night theme on a square of its page
  colour: ornate from 64px, the plain B below (`src-tauri/icons/source/`).
- **The title bar is the app's own** (Windows and Linux; on macOS the
  system's buttons sit over it): the logo, the search tabs, then empty
  space to drag the window by (double-click maximises), then Modules,
  Settings and About, and square minimise, maximise and close buttons
  (close has the same quiet hover as the other buttons, not red). Window buttons are left out under a tiling
  window manager, and the drag space shrinks to 16px there (48px
  elsewhere), leaving the room to the tabs. Invisible edges 5px deep (corners 12px) resize the
  window (`window-edges.svelte`), since Linux desktops give a frameless
  window none. Settings offers "Use the system title bar" instead.
- **The search tabs** run along the top. The open tab joins the search
  block below it (page colour, no border between), which spans the whole
  window: everything below the tabs belongs to that search.
- **Tab rows stay on one line** (search tabs and parallel tabs,
  `tab-scroller.svelte`): when the tabs don't fit, ‹ › arrows appear at
  the ends to page through them, dimmed where they can go no further; the
  wheel scrolls the row, and the selected or focused tab is scrolled into
  view. A search tab's label stops at 200px with "…", and a label cut
  short shows in full in its tooltip.
- **Every tab has a menu** (`tab-menu.svelte`; right-click, the
  Menu key or Shift+F10): Close, Close others, Close tabs to the right
  (left in a right-to-left interface), and for parallel tabs Close all;
  a middle click closes the tab. The only search can’t be closed (it has
  no ×, leaving its label the room, and Close is dimmed).
- **The search block is one row:** the search box, then the place control
  (‹ Genesis 2:1 ▾ ›, which opens the reference picker), then Parallel. The
  reference picker is therefore always in the same place, top right, in
  every search.
- **Each pane has a header row, and both are the same height,** so their
  rules form one line across the window: the main pane's holds its Bible
  selector and, during a word search, the results summary ("46 verses with
  “noah”, in 9 books"); the parallel pane's holds its tabs, with each
  parallel text's own Bible selector just below.
- **Parallel tabs** sit on a darker strip; the selected one takes the page
  colour and opens into its content with no border under it.
- **The Parallel button only shows and hides the parallel pane** (Ctrl+\),
  keeping its tabs; a check mark and the selection fill show it's on.
  Texts are added with the pane's +, or, while it has none, from the list
  the empty pane shows ("Choose a text to show next to John 1"). Closing
  the last tab hides the pane.

## Controls

- **DaisyUI components** (`btn`, `menu`, `tabs`, `modal`), styled square by
  the themes, with icons from `@lucide/svelte`. Buttons:
  - the one main action in view: filled primary;
  - other actions (Parallel, Bible selectors): outlined, primary or border
    colour;
  - small actions (+, arrows): text in primary, no box.
- **A tab opened from another (a word's menu, "Show in context", a lexicon
  chip) goes just to its right**, like a link opened in a new browser tab;
  the + button adds at the end.
- **Large dialogs** (Modules, Settings, About, the reference picker) are
  modal and fill most of the window.
- **Settings** is a dialog with its sections down the side (Appearance,
  Reading, Language). Every change applies at once, with no Save button,
  over a light backdrop so the page can be seen changing behind it.
- **A choice among a few options is a joined group** (DaisyUI `join`):
  buttons sharing their borders, the chosen one filled with a primary
  edge, built from real radio buttons so Tab enters the group and the
  arrow keys change the choice. One click, where a drop-down takes two.
  A long list that will grow (interface languages) stays a drop-down.
  Checkboxes are DaisyUI's, square, in the primary colour.
- **Controls whose place matters don't move.** A control that can't act
  right now (the chapter arrows at the first chapter) is dimmed, with
  `aria-disabled` and a tooltip saying why, rather than hidden. A control
  that only makes sense sometimes (Back in a lexicon tab) appears only
  then, and names where it goes ("← λόγος").

## Tooltips and menus

- **One shared tooltip per pane**, positioned with Floating UI
  (`tip-tooltip.svelte` with `data-tip`, or `footnote-tooltip.svelte`),
  shown on hover and on keyboard focus. Never CSS tooltips (their hidden
  boxes widened panes and made columns scroll sideways) and never `title`
  (slow, and not shown on focus).
- **Menus** open beside what was clicked, take focus, move with the arrow
  keys, choose with Enter (the first item is the usual choice), and close
  with Escape or a click elsewhere, returning focus.

## Keyboard and screen readers

- Everything can be reached and used from the keyboard.
- A control's accessible name says what it acts on ("Show John 3:16 in
  context", a book button's full name), not just its visible label.
- When something focused disappears, move focus somewhere sensible (a
  lexicon tab's heading when Back goes away).
- A closed dialog gives focus back to the button that opened it. Closed
  with Escape, the button keeps focus and shows it; closed with the mouse,
  it lets go, so no focus ring is left behind. Focus rings are 2px in the
  primary colour, drawn just inside the control, never the browser's
  default blue: one rule in `app.css` for the whole app. Text fields and
  drop-downs instead turn their own border primary while they have focus
  (with the mouse too), one box, never a second outline around them.
- Shortcuts are shown in tooltips and `aria-keyshortcuts`. Escape steps
  back one thing at a time: closing suggestions, then clearing a search.

## Before calling it done

- [ ] Theme colours only; primary only on controls and ornaments; links in
      text quiet and underlined; square, flat, ruled.
- [ ] Every new string the app shows is in `en-US.json` (labels,
      aria-labels, tooltips, separators), `en-XA` regenerated, and the
      screen checked in `en-XA`.
- [ ] Plain words; any unavoidable technical term explained.
- [ ] Works by keyboard; accessible names say what they act on; focus
      handled when things appear or disappear.
- [ ] Tooltips through the pane's shared tooltip.
- [ ] Logical properties, `lang`/`dir` on original-language text.
- [ ] New tabs beside the one they came from.
- [ ] Nothing offered that leads to an empty result.
- [ ] Figures in IBM Plex Sans are lining and equal-width.
- [ ] Tried in Night, Day and Paper, and at 640 × 480 and 480 × 360.
