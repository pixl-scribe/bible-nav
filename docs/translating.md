# Translating Bible Nav

The Scriptures should be open to all, in any language
([GOALS.md](../GOALS.md), goal 6). This page explains how Bible Nav's own
words (its menus, buttons and messages) are translated, and how you can
help. The Bibles and lexicons themselves are modules with their own
languages; they aren't translated here.

## We need native speakers to check our drafts

Bible Nav's translations so far were **drafted by an AI** (Claude) from the
English. A draft can be fluent and still wrong: a grammar term a Bible
student wouldn't recognise, a phrase that's polite in one country and odd
in another, a privacy notice that promises more or less than the English.
For readers who rely on what the app tells them, especially where reading
the Bible is dangerous, that matters.

So **drafts are offered only in development builds** (Settings → Language,
under "Machine-translated drafts"), and a language is released only after a
native speaker who reads the Bible in that language has checked it. If
that's you, please help: see [How to check a draft](#how-to-check-a-draft).

| Language | File | Status |
|---|---|---|
| English | `src/locales/en-US.json` | Source |
| Deutsch (German) | `src/locales/de.json` | AI draft, needs checking |
| Español (Spanish) | `src/locales/es.json` | AI draft, needs checking |
| Français (French) | `src/locales/fr.json` | AI draft, needs checking |
| Русский (Russian) | `src/locales/ru.json` | AI draft, needs checking |
| 日本語 (Japanese) | `src/locales/ja.json` | AI draft, needs checking |
| 한국어 (Korean) | `src/locales/ko.json` | AI draft, needs checking |
| 简体中文 (Simplified Chinese) | `src/locales/zh-Hans.json` | AI draft, needs checking |

## How to check a draft

1. Run Bible Nav from source (`npm i`, then `npm run tauri dev`; see the
   [README](../README.md)) and choose your language in Settings →
   Language.
2. Use the app as you normally would: search, open the reference picker
   (Ctrl+G), the parallel pane, a lexicon, the Modules dialog and Settings.
   Hover over Greek words in the Textus Receptus to see the grammar
   descriptions.
3. Read the language's file alongside the English (`en-US.json`); each line
   has the same key. Note anything wrong, unnatural, or unclear.
4. Send your corrections as a GitHub issue or pull request. A list of
   "key: what it says → what it should say" is fine; you don't need to
   edit JSON.

Things to look at first, in every language:

- **Words for Bible students without Greek or Hebrew** (goal 9): the
  grammar terms (`morph.*`) should be the ones your language's Bible
  students know, in plain words where possible.
- **The privacy and safety text** (`modules.download.online`,
  `modules.download.caution`): it must say exactly what the English says,
  no more and no less.
- **The licence** (`about.copyright`): "freely given" and "no warranty".
- **Church words**: the names your Bibles use for the Old and New
  Testaments, chapters and verses, and "words of Jesus".
- Each language's notes below.

## Rules for translations

- Keep every `{placeholder}` exactly as it is; you may move it.
- Plurals use ICU's form: `{count, plural, one {# verse} other {# verses}}`.
  Give every form your language needs (Russian: `one`, `few`, `many`,
  `other`; French and Spanish: `one`, `many`, `other`; Chinese, Japanese and
  Korean: `other`). The test tells you if one is missing.
- Use your language's own quotation marks, and the typographic apostrophe
  (’), never the straight one ('): in these files a straight apostrophe
  can hide the text after it.
- Some templates join smaller pieces, such as `morph.case-number-gender`
  ("{case} {number} {gender}"). Reorder them, or add words around the
  pieces, as your grammar needs.
- `npm test` checks every file: same keys as English, same placeholders,
  every plural form.

## What stays English for now

- **Typed references:** the reference parser reads English book names, so
  "Gen 1:3" works in every language and "1. Mose 1,3" doesn't yet.
- **Search syntax** (`exact:`, `G3056`): the same in every language on
  purpose, so a search can be shared.
- **Module text:** Bible text, book names, lexicon entries and module
  names come from each module, in its own language.

## Adding a language

1. Copy `src/locales/en-US.json` to `src/locales/<code>.json` (a BCP 47
   code such as `pt-BR` or `zh-Hant`) and translate it.
2. Register it in `src/lib/services/settings/i18n-service.svelte.ts`: a `register`
   line, and an entry in `LANGUAGES` with its name in itself and
   `draft: true` until a native speaker has checked it.
3. Run `npm test`.

When a native speaker has checked a draft, remove its `draft: true` and
update the table above; release builds then offer it.

Translations are contributions to Bible Nav; see
[CONTRIBUTING.md](../CONTRIBUTING.md).

## Notes on each draft

**Deutsch.** Addresses the reader as *Sie*. Keyboard keys as on German
keyboards (*Strg+G*; Ctrl+\ is *Strg+\\*, which needs AltGr on a German
keyboard: check it still makes sense). Grammar in the order German grammars
use ("Indikativ Präsens Aktiv"); check *zweiter Aorist* against *starker
Aorist* or *Aorist II*. The preview label says "Genesis 1", not "1. Mose 1".

**Español.** Addresses the reader as *usted*, in a neutral Spanish that
leans towards Spain in places ("vuestro" for the plural possessive,
"Ajustes", "equipo"); readers in Latin America may prefer "de ustedes",
"Configuración", "computadora". Quotation marks are «».

**Français.** Addresses the reader as *vous*. French spacing before : ; ? !
and inside « » uses a narrow no-break space. Grammar in the French order
("indicatif présent actif"); check *aoriste second* and *déponent*.

**Русский.** The search summary is built differently from the English to
keep the grammar right: "любая форма λόγος: 330 стихов в 27 книгах".
Grammar terms are full phrases ("именительный падеж, единственное число,
мужской род"); check *отложительный глагол* for deponent. Book and
Testament names follow the Synodal translation (Бытие, Ветхий Завет).

**日本語.** Polite (です・ます) for sentences. Check the grammar terms
(中動態, 形式所相 for deponent, 第二アオリスト) and the counter for books
(書). Book names follow common Japanese Bibles (創世記).

**한국어.** Polite (-습니다, -세요). Bible terms follow the Korean Revised
Version (개역개정): 헬라어 for Greek, as churches say. Check 디포넌트 for
deponent and 부정과거 for aorist.

**简体中文.** Bible terms follow the Chinese Union Version (和合本). Grammar
terms follow Chinese Greek grammars (关身语态 for middle, 异态动词 for
deponent, 不定过去时 for aorist): check them. A computer set to Traditional
Chinese also gets this Simplified draft until a `zh-Hant` translation
exists.
