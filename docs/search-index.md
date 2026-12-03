# Search indexes for original-language Bibles

Bible Nav searches a Greek Bible (and, later, the Hebrew) by word form,
dictionary form (lemma), Strong's number and grammar. It doesn't ship the
indexes for this inside the modules: it builds them itself from a module's
own word data, the first time that Bible is searched. This keeps module
downloads and the app small (the Scrivener TR is about 3.5 MB compressed
either way), and leaves each signed module exactly as published.

The code is `src-tauri/src/modules/search_index.rs` (building and storing)
and `src-tauri/src/modules/word_search.rs` (searching).

## What an index is built from

A Bible module whose words carry their data (module format 3): every word
is stored as `{style: "w", strong, lemma, morph, txt}`. The index holds
nothing the module doesn't: it can always be rebuilt from it.

So far indexes are built for Greek Bibles (`languageCode` `grc`).

## Word rules

**Plain form**, for searching accents aside: decompose the word (Unicode
NFD), drop every combining mark (accents, breathings, iota subscript,
diaeresis), drop anything that isn't a letter, lower case, and write final
sigma as sigma. "Ἐφεσίνης" is "εφεσινησ"; "ᾠδαῖς" is "ωδαισ".

**Latin key**, for searching in Latin letters, from the plain form:

| Greek | Key |
|---|---|
| α β δ ε ζ ι κ λ μ ν ξ ο π ρ σ τ | a b d e z i k l m n x o p r s t |
| η, ω | e, o (long and short vowels alike) |
| θ φ χ ψ | th ph ch ps |
| υ | u |
| γ before γ κ ξ χ | n ("αγγελοσ" is "angelos") |

Letters with no key (stigma) are left out.

**What's typed in Latin letters**, as a key: accents and macrons off, lower
case; kh as ch, f as ph, y as u, c as k (ch stays); an h not after t, p or c
dropped (so "hodos" and "rhema" match ὁδός and ῥῆμα); g before g, k, x or ch
as n ("aggelos" is "angelos").

**Exact key**, for `word:`: the letters with their accents and breathings,
lower case, a grave accent counted as acute, final sigma as sigma (NFC).
So ἤ (or), ἡ (the) and ἦ (truly) stay apart, and ἢ is ἤ.

Test cases, worked out independently in Python from real TR words, are in
`src-tauri/test-vectors/search-forms/` (`make-vectors.py` writes them).

## The index

A small SQLite database:

| Part | Holds |
|---|---|
| `meta` | `indexFormat`, `moduleId`, `moduleVersion`, `moduleSha256`, `languageCode` |
| `lemmas` | `id`, `lemma` (as in the module), `plainForm`, `latinKey`, `verses` (how many verses use it) |
| `morphs` | `id`, `morph` (grammar code) |
| `forms_fts` | per verse: its words' plain forms, in order |
| `latin_fts` | per verse: its words' Latin keys, in order |
| `lemmas_fts` | per verse: its words' lemma ids, as tokens `l<id>` |
| `strongs_fts` | per verse: its words' Strong's numbers, as tokens `g3056` |
| `morphs_fts` | per verse: its words' grammar ids, as tokens `m<id>` |
| `forms_vocab`, `latin_vocab` | word lists over the first two, for suggestions |

The `_fts` tables are FTS5, contentless (`content=''`), with
`unicode61 remove_diacritics 0`, one row per verse (`rowid` is the verse's
id). A word counted as two (ἱνατί: ἵνα + τίς) gives one token per lemma and
number. The TR's index is about 3.6 MB and builds in about half a second.

## Searching

Typed into the search box of a Greek Bible (a verse must match every term):

| Typed | Finds |
|---|---|
| `lemma:λόγος`, `lemma:logos` | every form of the word (`lemmas_fts`) |
| `word:λόγον` | exactly this word (plain form in `forms_fts`, then the exact key checked in each verse) |
| `G3056` | Strong's number (`strongs_fts`) |
| `λογος`, `logos` | this form, accents aside, in Greek or Latin letters |
| `"en arche"` | a phrase |

Clicking a Greek word offers "Every form of this word" (`lemma:`) and
"Exactly this word" (`word:`), which write these searches into the box.

Nothing typed reaches FTS5 as query syntax: every token is made plain and
quoted, and bound as a parameter. Results are always read back from the
signed module; the words to highlight are found from each verse's own word
data, not from the index.

## Where indexes are kept

- **A normal install:** in the app's cache folder, under `search/`, one file
  per module version: `<id>-<version>-<first 16 hex digits of the module's
  SHA-256>.search.db`. Never in the modules folder, which holds only signed
  files meant to be shared.
- **A portable copy:** only in memory, built each run, so nothing is written
  to the computer.

An index is used only if its `meta` names the module's exact file hash and
this app's `indexFormat`; otherwise it's built again. It's built under a
temporary name and renamed into place when complete. Whenever the modules
folder is scanned, index files of modules no longer in use are deleted
(only files of this app's naming in its own `search/` folder).

An index isn't signed: it can be rebuilt at any time and never changes the
text shown. At worst a damaged or altered index could hide or add search
hits, which rebuilding it corrects.
