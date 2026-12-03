//! Searching a Greek Bible through its search index (`search_index.rs`;
//! docs/search-index.md). What the reader types is read into terms, and a
//! verse must match every term:
//!
//! - `lemma:λόγος` (or `lemma:logos`): every form of the word, by its lemma;
//! - `word:λόγον`: exactly this word, spelled with these accents and
//!   breathings (case, and grave for acute, aside), so ἤ, ἡ and ἦ differ;
//! - `G3056`: a Strong's number;
//! - plain words, Greek or Latin letters, accents aside (`λογος`, `logos`),
//!   and phrases in quotes (`"en arche"`).
//!
//! As with English search, nothing typed reaches FTS5 as syntax: every
//! token is made plain and quoted, and bound as a parameter.

use std::collections::{BTreeSet, HashMap};

use rusqlite::{params_from_iter, Connection};
use serde_json::Value;
use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

use super::error::Result;
use super::lexicon::normalize_strong;
use super::queries::{assign_note_starts, attach_headings, verse_from_row, IndexedVerse, VERSE_COLUMNS};
use super::search_index::{is_latin, latin_key, plain_form, typed_latin_key};

/// One part of a search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Term {
    /// Every form of a lemma, as typed after `lemma:`.
    Lemma(String),
    /// Exactly this spelling (`word:`), as an exact key.
    Word(String),
    /// A Strong's number in normal form, such as "G3056".
    Strong(String),
    /// Plain Greek forms, one word or a phrase.
    Forms(Vec<String>),
    /// Latin keys, one word or a phrase.
    Latin(Vec<String>),
}

/// A word's exact key: its letters with their accents and breathings,
/// lower case, a grave accent counted as acute, final sigma as sigma.
pub fn exact_key(text: &str) -> String {
    let mut out = String::new();
    for c in text.nfd() {
        if is_combining_mark(c) {
            out.push(if c == '\u{0300}' { '\u{0301}' } else { c });
        } else if c.is_alphabetic() {
            for lower in c.to_lowercase() {
                out.push(if lower == '\u{03C2}' { '\u{03C3}' } else { lower });
            }
        }
    }
    out.nfc().collect()
}

/// The pieces of a search: words, and quoted phrases, each with any
/// `name:` prefix it had.
fn pieces(search: &str) -> Vec<(Option<String>, String, bool)> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut prefix: Option<String> = None;
    let mut quoted = false;
    let mut in_quotes = false;
    let mut finish = |current: &mut String, prefix: &mut Option<String>, quoted: &mut bool| {
        let text = current.trim().to_string();
        if !text.is_empty() {
            out.push((prefix.take(), text, *quoted));
        }
        current.clear();
        *prefix = None;
        *quoted = false;
    };
    for c in search.chars() {
        match c {
            '"' | '\u{201C}' | '\u{201D}' => {
                if in_quotes {
                    finish(&mut current, &mut prefix, &mut quoted);
                } else {
                    // A quote right after a prefix belongs to it: lemma:"Ἄρειος Πάγος".
                    if !current.is_empty() && !current.ends_with(':') {
                        finish(&mut current, &mut prefix, &mut quoted);
                    }
                    if let Some(name) = current.strip_suffix(':') {
                        prefix = Some(name.to_lowercase());
                        current.clear();
                    }
                    quoted = true;
                }
                in_quotes = !in_quotes;
            }
            c if c.is_whitespace() && !in_quotes => finish(&mut current, &mut prefix, &mut quoted),
            ':' if !in_quotes && prefix.is_none() && matches!(current.to_lowercase().as_str(), "lemma" | "word") => {
                prefix = Some(current.to_lowercase());
                current.clear();
            }
            c => current.push(c),
        }
    }
    finish(&mut current, &mut prefix, &mut quoted);
    out
}

/// The terms of a search; empty if it holds nothing to look for.
pub fn parse(search: &str) -> Vec<Term> {
    let mut terms = Vec::new();
    for (prefix, text, quoted) in pieces(search) {
        match prefix.as_deref() {
            Some("lemma") => terms.push(Term::Lemma(text)),
            Some("word") => {
                if is_latin(&text) {
                    terms.push(Term::Latin(vec![typed_latin_key(&text)]));
                } else {
                    terms.push(Term::Word(exact_key(&text)));
                }
            }
            _ => {
                if !quoted {
                    if let Some(number) = strong_number(&text) {
                        terms.push(Term::Strong(number));
                        continue;
                    }
                }
                let words: Vec<&str> = text.split_whitespace().collect();
                if is_latin(&text) {
                    let keys: Vec<String> = words.iter().map(|w| typed_latin_key(w)).filter(|k| !k.is_empty()).collect();
                    if !keys.is_empty() {
                        terms.push(Term::Latin(keys));
                    }
                } else {
                    let forms: Vec<String> = words.iter().map(|w| plain_form(w)).filter(|f| !f.is_empty()).collect();
                    if !forms.is_empty() {
                        terms.push(Term::Forms(forms));
                    }
                }
            }
        }
    }
    terms
}

/// "G3056", "g03056" or "H430" as a Strong's number in normal form.
fn strong_number(text: &str) -> Option<String> {
    let mut chars = text.chars();
    let first = chars.next()?;
    let rest: String = chars.collect();
    if !matches!(first, 'G' | 'g' | 'H' | 'h') || rest.is_empty() || !rest.chars().next()?.is_ascii_digit() {
        return None;
    }
    normalize_strong(text)
}

/// An FTS5 query of quoted tokens: one token, or a phrase.
fn quoted(tokens: &[String]) -> String {
    format!("\"{}\"", tokens.join(" ").replace('"', ""))
}

/// The lemmas a `lemma:` term means: the lemma as written, else every
/// lemma with that plain form (accents aside), or, typed in Latin letters,
/// with that Latin key.
fn lemmas_for(index: &Connection, text: &str) -> Result<Vec<(i64, String)>> {
    let mut statement = index.prepare_cached("SELECT id, lemma FROM lemmas WHERE lemma = ?1")?;
    let nfc: String = text.nfc().collect();
    let exact: Vec<(i64, String)> = statement
        .query_map([&nfc], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    if !exact.is_empty() {
        return Ok(exact);
    }
    let (column, key) = if is_latin(text) {
        ("latinKey", typed_latin_key(text))
    } else {
        ("plainForm", plain_form(text))
    };
    let mut statement = index.prepare(&format!("SELECT id, lemma FROM lemmas WHERE {column} = ?1"))?;
    let found = statement
        .query_map([key], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(found)
}

/// The verse ids matching one FTS table query.
fn fts_ids(index: &Connection, table: &str, query: &str) -> Result<BTreeSet<i64>> {
    let mut statement = index.prepare_cached(&format!("SELECT rowid FROM {table} WHERE {table} MATCH ?1"))?;
    let ids = statement
        .query_map([query], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(ids)
}

/// A search worked out against the index: the terms, and for `lemma:`
/// terms the lemmas they mean, for marking the matched words.
pub struct Search {
    terms: Vec<Term>,
    /// For each `lemma:` term in order, the lemmas it means, with their ids.
    lemmas: Vec<Vec<(i64, String)>>,
}

impl Search {
    pub fn new(index: &Connection, search: &str) -> Result<Self> {
        let terms = parse(search);
        let mut lemmas = Vec::new();
        for term in &terms {
            if let Term::Lemma(text) = term {
                lemmas.push(lemmas_for(index, text)?);
            }
        }
        Ok(Self { terms, lemmas })
    }

    /// The ids of every matching verse, in Bible order.
    pub fn verse_ids(&self, index: &Connection, module: &Connection) -> Result<Vec<i64>> {
        if self.terms.is_empty() {
            return Ok(Vec::new());
        }
        let mut found: Option<BTreeSet<i64>> = None;
        let mut lemma_sets = self.lemmas.iter();
        let mut needs_check = false;
        for term in &self.terms {
            let ids = match term {
                Term::Lemma(_) => {
                    let ids: Vec<String> = lemma_sets
                        .next()
                        .map(|found| found.iter().map(|(id, _)| format!("\"l{id}\"")).collect())
                        .unwrap_or_default();
                    if ids.is_empty() {
                        BTreeSet::new()
                    } else {
                        fts_ids(index, "lemmas_fts", &ids.join(" OR "))?
                    }
                }
                Term::Strong(number) => fts_ids(index, "strongs_fts", &quoted(&[number.to_lowercase()]))?,
                Term::Word(key) => {
                    needs_check = true;
                    fts_ids(index, "forms_fts", &quoted(&[plain_form(key)]))?
                }
                Term::Forms(forms) => fts_ids(index, "forms_fts", &quoted(forms))?,
                Term::Latin(keys) => fts_ids(index, "latin_fts", &quoted(keys))?,
            };
            found = Some(match found {
                None => ids,
                Some(before) => before.intersection(&ids).copied().collect(),
            });
        }
        let mut ids: Vec<i64> = found.unwrap_or_default().into_iter().collect();
        // `word:` was looked up accents aside; keep the verses where the
        // word is spelled exactly so.
        if needs_check && !ids.is_empty() {
            let children = children_of(module, &ids)?;
            ids.retain(|id| {
                children.get(id).is_some_and(|json| {
                    self.terms.iter().all(|term| match term {
                        Term::Word(key) => words_in(json).iter().any(|w| exact_key(&w.txt) == *key),
                        _ => true,
                    })
                })
            });
        }
        Ok(ids)
    }

    /// The words of a verse (`children` as stored) that match any term,
    /// each spelling once, for the page to highlight.
    pub fn matched_words(&self, children: &str) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for word in words_in(children) {
            let plain = plain_form(&word.txt);
            let mut lemma_sets = self.lemmas.iter();
            let hit = self.terms.iter().any(|term| match term {
                Term::Lemma(_) => lemma_sets.next().is_some_and(|found| {
                    found.iter().any(|(_, lemma)| {
                        word.lemmas.contains(lemma) || word.lemma.as_ref() == Some(lemma)
                    })
                }),
                Term::Strong(number) => word.strongs.iter().any(|n| n == number),
                Term::Word(key) => exact_key(&word.txt) == *key,
                Term::Forms(forms) => forms.contains(&plain),
                Term::Latin(keys) => keys.contains(&latin_key(&plain)),
            });
            if hit && !out.contains(&word.txt) {
                out.push(word.txt.clone());
            }
        }
        out
    }
}

/// A word of a verse, with its data split into parts.
struct Word {
    txt: String,
    lemma: Option<String>,
    lemmas: Vec<String>,
    strongs: Vec<String>,
}

fn words_in(children: &str) -> Vec<Word> {
    fn walk(items: &[Value], out: &mut Vec<Word>) {
        for item in items {
            let Some(object) = item.as_object() else { continue };
            match object.get("style").and_then(Value::as_str) {
                Some("f") => {}
                Some("w") => {
                    let text = |key: &str| object.get(key).and_then(Value::as_str).map(str::to_string);
                    let lemma = text("lemma");
                    out.push(Word {
                        txt: text("txt").unwrap_or_default(),
                        lemmas: lemma.as_deref().map(|l| l.split(' ').map(str::to_string).collect()).unwrap_or_default(),
                        lemma,
                        strongs: text("strong")
                            .unwrap_or_default()
                            .split_whitespace()
                            .filter_map(normalize_strong)
                            .collect(),
                    });
                }
                _ => {
                    if let Some(children) = object.get("children").and_then(Value::as_array) {
                        walk(children, out);
                    }
                }
            }
        }
    }
    let items: Vec<Value> = serde_json::from_str(children).unwrap_or_default();
    let mut out = Vec::new();
    walk(&items, &mut out);
    out
}

fn children_of(module: &Connection, ids: &[i64]) -> Result<HashMap<i64, String>> {
    let mut out = HashMap::new();
    for chunk in ids.chunks(500) {
        let placeholders = vec!["?"; chunk.len()].join(", ");
        let mut statement = module.prepare(&format!("SELECT id, children FROM verses WHERE id IN ({placeholders})"))?;
        let rows = statement.query_map(params_from_iter(chunk), |row| Ok((row.get(0)?, row.get(1)?)))?;
        for row in rows {
            let (id, children) = row?;
            out.insert(id, children);
        }
    }
    Ok(out)
}

/// A lemma offered while the reader types, and how many verses have it.
#[derive(Debug, serde::Serialize)]
pub struct LemmaSuggestion {
    pub lemma: String,
    pub verses: u32,
}

/// Lemmas beginning with `prefix`, typed in Greek (accents aside) or Latin
/// letters, the most used first.
pub fn lemma_suggestions(index: &Connection, prefix: &str, limit: u32) -> Result<Vec<LemmaSuggestion>> {
    let (column, key) = if is_latin(prefix) {
        ("latinKey", typed_latin_key(prefix))
    } else {
        ("plainForm", plain_form(prefix))
    };
    if key.is_empty() {
        return Ok(Vec::new());
    }
    let end = format!("{key}\u{10FFFF}");
    let mut statement = index.prepare(&format!(
        "SELECT lemma, verses FROM lemmas WHERE {column} >= ?1 AND {column} < ?2
         ORDER BY {column} <> ?1, verses DESC, lemma LIMIT ?3"
    ))?;
    let found = statement
        .query_map(rusqlite::params![key, end, limit], |row| {
            Ok(LemmaSuggestion { lemma: row.get(0)?, verses: row.get(1)? })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(found)
}

/// The sid of every matching verse, in Bible order.
pub fn sids(module: &Connection, index: &Connection, search: &str) -> Result<Vec<String>> {
    let ids = Search::new(index, search)?.verse_ids(index, module)?;
    let mut statement = module.prepare_cached("SELECT sid FROM verses WHERE id = ?1")?;
    ids.iter()
        .map(|id| Ok(statement.query_row([id], |row| row.get(0))?))
        .collect()
}

/// One page of the matching verses, each with its result number and the
/// words that matched in it.
pub fn verses(
    module: &Connection,
    index: &Connection,
    search: &str,
    offset: u32,
    limit: u32,
) -> Result<Vec<IndexedVerse>> {
    let search = Search::new(index, search)?;
    let ids = search.verse_ids(index, module)?;
    let page: Vec<i64> = ids.iter().skip(offset as usize).take(limit as usize).copied().collect();
    if page.is_empty() {
        return Ok(Vec::new());
    }
    let placeholders = vec!["?"; page.len()].join(", ");
    let mut statement = module.prepare(&format!(
        "SELECT {VERSE_COLUMNS} FROM verses WHERE id IN ({placeholders}) ORDER BY id"
    ))?;
    let mut verses = statement
        .query_map(params_from_iter(&page), verse_from_row)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for verse in verses.iter_mut() {
        verse.matches = search.matched_words(&verse.children);
    }
    assign_note_starts(module, verses.iter_mut())?;
    attach_headings(module, &mut verses)?;
    Ok(verses
        .into_iter()
        .zip(i64::from(offset)..)
        .map(|(verse, idx)| IndexedVerse { idx, verse })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_terms() {
        let lo = "\u{03BB}\u{03CC}\u{03B3}\u{03BF}\u{03C2}"; // λόγος
        assert_eq!(parse(&format!("lemma:{lo}")), vec![Term::Lemma(lo.into())]);
        assert_eq!(parse("G03056"), vec![Term::Strong("G3056".into())]);
        assert_eq!(parse("logos"), vec![Term::Latin(vec!["logos".into()])]);
        assert_eq!(
            parse("\"en arche\" Lemma:logos"),
            vec![
                Term::Latin(vec!["en".into(), "arche".into()]),
                Term::Lemma("logos".into())
            ]
        );
        assert_eq!(
            parse(&format!("{lo} OR")),
            vec![Term::Forms(vec![plain_form(lo)]), Term::Latin(vec!["or".into()])]
        );
        let two = "lemma:\"\u{1F0C}\u{03C1}\u{03B5}\u{03B9}\u{03BF}\u{03C2} \u{03A0}\u{03AC}\u{03B3}\u{03BF}\u{03C2}\"";
        assert_eq!(parse(two).len(), 1);
        assert!(parse("  ").is_empty());
    }

    /// Searches the real TR each way. Skipped when the export isn't there.
    #[test]
    fn searches_the_tr() {
        use crate::modules::db::ModuleDb;
        use crate::modules::integrity::sidecars;
        use crate::modules::trust::Trust;
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../bible-nav-modules/exports/grc_scrivener-1.0.0.db");
        if !path.exists() {
            eprintln!("skipped: no grc_scrivener export");
            return;
        }
        let module = ModuleDb::open_checked(
            &path,
            &sidecars(&path),
            "grc_scrivener-1.0.0.db",
            &Trust::only(
                &[
                    crate::modules::keys::built_in_module_keys(),
                    vec![crate::modules::keys::development_key()],
                ]
                .concat(),
            ),
        )
        .unwrap();
        let index = Connection::open_in_memory().unwrap();
        crate::modules::search_index::build(&module, &index).unwrap();
        let conn = module.conn();
        let count = |search: &str| sids(conn, &index, search).unwrap().len();
        let logos = "\u{03BB}\u{03CC}\u{03B3}\u{03BF}\u{03C2}";
        let every = count(&format!("lemma:{logos}"));
        assert!(every > 300, "lemma:logos {every}");
        assert_eq!(count("lemma:logos"), every);
        assert_eq!(count("G3056"), every);
        // One form is fewer; typed in Greek or Latin letters it's the same.
        let one = count("logos");
        assert!(one > 0 && one < every);
        assert_eq!(count(logos), one);
        assert_eq!(count(&format!("word:{logos}")), one);
        // John 1:1 has the phrase "en arche" and logos.
        let both = sids(conn, &index, "\"en arche\" lemma:logos").unwrap();
        assert!(both.contains(&"JHN 1:1".to_string()), "{both:?}");
        // The words to highlight in John 1:1: every form of logos there.
        let page = verses(conn, &index, "lemma:logos", 0, 2000).unwrap();
        let john = page.iter().find(|v| v.verse.sid == "JHN 1:1").unwrap();
        assert_eq!(john.verse.matches.len(), 1, "{:?}", john.verse.matches);
        assert!(john.verse.matches[0].starts_with("\u{03BB}\u{03CC}\u{03B3}"));
        // Suggestions: typing "log" offers logos among the first.
        let offered = lemma_suggestions(&index, "log", 5).unwrap();
        assert!(offered.iter().any(|s| s.lemma == logos), "{offered:?}");
        // Nothing typed, nothing found.
        assert_eq!(count(""), 0);
    }

    #[test]
    fn exact_keys_keep_accents_and_breathings() {
        // ἤ (or), ἡ (the), ἦ (truly) differ; ἢ (grave) is ἤ.
        let e_or = exact_key("\u{1F24}");
        assert_eq!(exact_key("\u{1F22}"), e_or);
        assert_ne!(exact_key("\u{1F21}"), e_or);
        assert_ne!(exact_key("\u{1F26}"), e_or);
        // Case and final sigma aside.
        assert_eq!(exact_key("\u{039B}\u{03CC}\u{03B3}\u{03BF}\u{03C2}"), exact_key("\u{03BB}\u{03CC}\u{03B3}\u{03BF}\u{03C3}"));
    }
}
