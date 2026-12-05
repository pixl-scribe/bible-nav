# UI style guide

How Bible Nav looks, reads and behaves. Each rule has its reason; when a
case isn't covered, follow the reason. Bible Nav is for elders and serious
Bible students, most without training in Greek or Hebrew
([GOALS.md](../GOALS.md), goal 9): clear and calm beats clever.

For a new screen or a large change, agree a mockup with the maintainer
before building it.

## Colour and theme

- **Use theme colours only:** DaisyUI 5's tokens (`primary`,
  `base-100`/`200`, `base-content`, with opacity such as
  `text-base-content/60`), never fixed colours. *Why: every theme (light,
  dark and the others in `app.css`) must work.*
- **Primary means "you can click this".** Links, chips, footnote markers,
  "Show in context" labels and hovered words use `primary`; plain text
  never does. *Why: readers learn to look for one colour.* Dimmed grey
  (`text-base-content/60`) is for secondary text such as labels and counts.
- **Highlights use primary at low strength:** the selected verse and its
  note share `pair-highlight` (primary at 20%); the word whose entry is
  open has a soft fill and underline (`app.css`).

## Type and text

- **The reading text** is a centered column at the width chosen in Settings
  (`textMaxWidths`), ragged at the line end (never justified), `text-lg`
  with relaxed leading. Verse labels are small (`text-xs`).
- **Greek and Hebrew** use their bundled fonts (Gentium Book, Ezra SIL),
  which `app.css` applies by Unicode range, so don't set fonts on them.
  Mark original-language text with `lang` (and `dir="rtl"` for Hebrew).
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

**Check:** run the app in the `en-XA` pseudo-locale. Every translated
string looks accented and lengthened, so any plain English on screen that
isn't module data was written directly in code.

## Controls

- **DaisyUI components** (`btn`, `menu`, `tabs`, `modal`), with icons from
  `@lucide/svelte`. Common buttons:
  - main action: `btn btn-sm btn-primary`;
  - chip or quiet action: `btn btn-soft btn-primary btn-xs` (or `btn-sm`);
  - secondary: `btn btn-outline btn-primary`; subtle: `btn btn-ghost`.
- **Tabs.** Search tabs are classic tabs joined to the content below; tabs
  in the parallel pane are boxes separated by short rules. **A tab opened
  from another (a word's menu, "Show in context", a lexicon chip) goes just
  to its right**, like a link opened in a new browser tab; the + button
  adds at the end.
- **Large dialogs** (Modules, About, the reference picker) are modal and
  fill most of the window.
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
- Shortcuts are shown in tooltips and `aria-keyshortcuts`. Escape steps
  back one thing at a time: closing suggestions, then clearing a search.

## Before calling it done

- [ ] Theme colours only; primary only on clickable things.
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
- [ ] Tried in a light and a dark theme, and at a narrow window width.
