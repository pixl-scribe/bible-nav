//! Searching a Greek Bible through its search index (`index.rs`;
//! docs/search-index.md). What the reader types is read into terms, and a
//! verse must match every term:
//!
//! - a word, as typed (`λόγος`, `λόγον`, `logos`): every form of it. A
//!   dictionary form stands for itself; any other form for the dictionary
//!   form(s) its words have in the text (decided 2026-12-05). `lemma:` is
//!   kept as another way to write it;
//! - `exact:λόγον`: exactly this word. Typed with accents and breathings it
//!   matches them (case, and grave for acute, aside), so ἤ, ἡ and ἦ differ;
//!   typed without them, or in Latin letters, any accenting. `word:` is kept
//!   as another way to write it;
//! - `G3056`: a Strong's number;
//! - phrases in quotes (`"en arche"`): those words in that order, accents
//!   aside.
//!
//! References ("John 1") are read by the page before a search gets here.
//! As with English search, nothing typed reaches FTS5 as syntax: every
//! token is made plain and quoted, and bound as a parameter.

use std::collections::{BTreeSet, HashMap};

use rusqlite::{params_from_iter, Connection};
use serde_json::Value;
use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

use crate::core::error::Result;
use crate::core::lexicon::normalize_strong;
use crate::core::bible::{assign_note_starts, attach_headings, verse_from_row, IndexedVerse, VERSE_COLUMNS};
use crate::core::search::index::{exact_key, is_latin, latin_key, plain_form, typed_latin_key};

/// One part of a search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Term {
    /// Every form of a word, as typed.
    Every(String),
    /// Exactly this spelling, with its accents (`exact:`), as an exact key.
    Exact(String),
    /// A Strong's number in normal form, such as "G3056".
    Strong(String),
    /// Plain Greek forms, one word or a phrase.
    Forms(Vec<String>),
    /// Latin keys, one word or a phrase.
    Latin(Vec<String>),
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
            ':' if !in_quotes && prefix.is_none() && matches!(current.to_lowercase().as_str(), "lemma" | "word" | "exact") => {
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
#[cfg(test)]
pub fn parse(search: &str) -> Vec<Term> {
    parse_typed(search).into_iter().map(|(term, _)| term).collect()
}

/// Each term with the text the reader typed for it.
fn parse_typed(search: &str) -> Vec<(Term, String)> {
    let mut terms = Vec::new();
    for (prefix, text, quoted) in pieces(search) {
        let words: Vec<&str> = text.split_whitespace().collect();
        let term = match prefix.as_deref() {
            Some("lemma") => Some(Term::Every(text.clone())),
            Some("exact" | "word") if words.len() == 1 && !is_latin(&text) && has_marks(&text) => {
                Some(Term::Exact(exact_key(&text)))
            }
            Some(_) => form_term(&text, &words),
            None => {
                if let Some(number) = (!quoted).then(|| strong_number(&text)).flatten() {
                    Some(Term::Strong(number))
                } else if words.len() > 1 {
                    form_term(&text, &words)
                } else {
                    Some(Term::Every(text.clone()))
                }
            }
        };
        if let Some(term) = term {
            terms.push((term, text));
        }
    }
    terms
}

/// Forms accents aside, in Greek or Latin letters: one word or a phrase.
fn form_term(text: &str, words: &[&str]) -> Option<Term> {
    if is_latin(text) {
        let keys: Vec<String> = words.iter().map(|w| typed_latin_key(w)).filter(|k| !k.is_empty()).collect();
        (!keys.is_empty()).then_some(Term::Latin(keys))
    } else {
        let forms: Vec<String> = words.iter().map(|w| plain_form(w)).filter(|f| !f.is_empty()).collect();
        (!forms.is_empty()).then_some(Term::Forms(forms))
    }
}

/// Whether Greek text carries accents, breathings or other marks.
fn has_marks(text: &str) -> bool {
    text.nfd().any(is_combining_mark)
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

/// The lemmas a word typed for every form means, the most used first:
/// the dictionary form(s) it is, else those its words have in the text.
/// Typed with accents and breathings, they must agree; typed without them,
/// or in Latin letters, they're set aside.
fn lemmas_for(index: &Connection, text: &str) -> Result<Vec<(i64, String)>> {
    let rows = |sql: &str, key: &str| -> Result<Vec<(i64, String)>> {
        let mut statement = index.prepare_cached(sql)?;
        let found = statement
            .query_map([key], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(found)
    };
    let lemma_sql = |column: &str| format!("SELECT id, lemma FROM lemmas WHERE {column} = ?1 ORDER BY verses DESC, lemma");
    let form_sql = |column: &str| {
        format!(
            "SELECT DISTINCT l.id, l.lemma, l.verses FROM form_lemmas f JOIN lemmas l ON l.id = f.lemmaId
             WHERE f.{column} = ?1 ORDER BY l.verses DESC, l.lemma"
        )
    };
    if is_latin(text) {
        let key = typed_latin_key(text);
        let found = rows(&lemma_sql("latinKey"), &key)?;
        return if found.is_empty() { rows(&form_sql("latinKey"), &key) } else { Ok(found) };
    }
    let plain = plain_form(text);
    if !has_marks(text) {
        let found = rows(&lemma_sql("plainForm"), &plain)?;
        return if found.is_empty() { rows(&form_sql("plainForm"), &plain) } else { Ok(found) };
    }
    let key = exact_key(text);
    let found: Vec<(i64, String)> = rows(&lemma_sql("plainForm"), &plain)?
        .into_iter()
        .filter(|(_, lemma)| exact_key(lemma) == key)
        .collect();
    if found.is_empty() {
        rows(&form_sql("exactKey"), &key)
    } else {
        Ok(found)
    }
}

/// The verse ids matching one FTS table query.
fn fts_ids(index: &Connection, table: &str, query: &str) -> Result<BTreeSet<i64>> {
    let mut statement = index.prepare_cached(&format!("SELECT rowid FROM {table} WHERE {table} MATCH ?1"))?;
    let ids = statement
        .query_map([query], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(ids)
}

/// A term worked out against the index.
#[derive(Debug, Clone)]
enum Find {
    /// Every form of these lemmas (ids and lemmas, the most used first).
    Lemmas(Vec<(i64, String)>),
    Strong(String),
    Exact(String),
    Forms(Vec<String>),
    Latin(Vec<String>),
}

/// What one term of a search looks for, for the page to say in words
/// ("every form of λόγος").
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TermSummary {
    /// "every" (every form of `lemmas`), "exact" (exactly this spelling),
    /// "form" (this form or phrase, accents aside) or "strong".
    pub kind: &'static str,
    /// What the reader typed for it.
    pub typed: String,
    pub lemmas: Vec<String>,
}

/// A search worked out against the index: each term with what it finds,
/// for choosing verses and marking the matched words.
pub struct Search {
    finds: Vec<(Find, String)>,
}

impl Search {
    pub fn new(index: &Connection, search: &str) -> Result<Self> {
        let mut finds = Vec::new();
        for (term, typed) in parse_typed(search) {
            let find = match term {
                Term::Every(text) => {
                    let lemmas = lemmas_for(index, &text)?;
                    if !lemmas.is_empty() {
                        Some(Find::Lemmas(lemmas))
                    } else {
                        // Not a word of this text's: look for the form
                        // itself, which finds nothing unless it's there.
                        let words: Vec<&str> = text.split_whitespace().collect();
                        form_term(&text, &words).map(Find::from)
                    }
                }
                term => Some(Find::from(term)),
            };
            match find {
                Some(find) => finds.push((find, typed)),
                // Nothing to look for in a term (only punctuation): the
                // search finds nothing rather than ignoring it.
                None => return Ok(Self { finds: vec![(Find::Forms(Vec::new()), typed)] }),
            }
        }
        Ok(Self { finds })
    }

    /// What each term looks for.
    pub fn summary(&self) -> Vec<TermSummary> {
        self.finds
            .iter()
            .map(|(find, typed)| {
                let (kind, lemmas) = match find {
                    Find::Lemmas(found) => ("every", found.iter().map(|(_, l)| l.clone()).collect()),
                    Find::Strong(_) => ("strong", Vec::new()),
                    Find::Exact(_) => ("exact", Vec::new()),
                    Find::Forms(_) | Find::Latin(_) => ("form", Vec::new()),
                };
                TermSummary { kind, typed: typed.clone(), lemmas }
            })
            .collect()
    }

    /// The ids of every matching verse, in Bible order.
    pub fn verse_ids(&self, index: &Connection, module: &Connection) -> Result<Vec<i64>> {
        if self.finds.is_empty() {
            return Ok(Vec::new());
        }
        let mut found: Option<BTreeSet<i64>> = None;
        let mut needs_check = false;
        for (find, _) in &self.finds {
            let ids = match find {
                Find::Lemmas(lemmas) => {
                    let ids: Vec<String> = lemmas.iter().map(|(id, _)| format!("\"l{id}\"")).collect();
                    fts_ids(index, "lemmas_fts", &ids.join(" OR "))?
                }
                Find::Strong(number) => fts_ids(index, "strongs_fts", &quoted(&[number.to_lowercase()]))?,
                Find::Exact(key) => {
                    needs_check = true;
                    fts_ids(index, "forms_fts", &quoted(&[plain_form(key)]))?
                }
                Find::Forms(forms) if forms.is_empty() => BTreeSet::new(),
                Find::Forms(forms) => fts_ids(index, "forms_fts", &quoted(forms))?,
                Find::Latin(keys) => fts_ids(index, "latin_fts", &quoted(keys))?,
            };
            found = Some(match found {
                None => ids,
                Some(before) => before.intersection(&ids).copied().collect(),
            });
        }
        let mut ids: Vec<i64> = found.unwrap_or_default().into_iter().collect();
        // `exact:` was looked up accents aside; keep the verses where the
        // word is spelled exactly so.
        if needs_check && !ids.is_empty() {
            let children = children_of(module, &ids)?;
            ids.retain(|id| {
                children.get(id).is_some_and(|json| {
                    self.finds.iter().all(|(find, _)| match find {
                        Find::Exact(key) => words_in(json).iter().any(|w| exact_key(&w.txt) == *key),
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
            let hit = self.finds.iter().any(|(find, _)| match find {
                Find::Lemmas(found) => found
                    .iter()
                    .any(|(_, lemma)| word.lemmas.contains(lemma) || word.lemma.as_ref() == Some(lemma)),
                Find::Strong(number) => word.strongs.iter().any(|n| n == number),
                Find::Exact(key) => exact_key(&word.txt) == *key,
                Find::Forms(forms) => forms.contains(&plain),
                Find::Latin(keys) => keys.contains(&latin_key(&plain)),
            });
            if hit && !out.contains(&word.txt) {
                out.push(word.txt.clone());
            }
        }
        out
    }
}

impl From<Term> for Find {
    fn from(term: Term) -> Self {
        match term {
            // Worked out in `Search::new`; never reaches here.
            Term::Every(_) => Find::Forms(Vec::new()),
            Term::Exact(key) => Find::Exact(key),
            Term::Strong(number) => Find::Strong(number),
            Term::Forms(forms) => Find::Forms(forms),
            Term::Latin(keys) => Find::Latin(keys),
        }
    }
}

/// What each term of a search looks for (see `TermSummary`).
pub fn describe(index: &Connection, search: &str) -> Result<Vec<TermSummary>> {
    Ok(Search::new(index, search)?.summary())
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

    const LOGOS: &str = "\u{03BB}\u{03CC}\u{03B3}\u{03BF}\u{03C2}"; // λόγος
    const LOGON: &str = "\u{03BB}\u{03CC}\u{03B3}\u{03BF}\u{03BD}"; // λόγον

    #[test]
    fn reads_terms() {
        // A word, or `lemma:` before it: every form.
        assert_eq!(parse(LOGOS), vec![Term::Every(LOGOS.into())]);
        assert_eq!(parse(&format!("lemma:{LOGOS}")), vec![Term::Every(LOGOS.into())]);
        assert_eq!(parse("logos"), vec![Term::Every("logos".into())]);
        // A single word in quotes too (quotes only keep it from being a
        // reference, as "ge" from Genesis).
        assert_eq!(parse("\"ge\""), vec![Term::Every("ge".into())]);
        assert_eq!(parse("G03056"), vec![Term::Strong("G3056".into())]);
        // exact: with accents keeps them; without, or in Latin, sets them aside.
        assert_eq!(parse(&format!("exact:{LOGON}")), vec![Term::Exact(exact_key(LOGON))]);
        assert_eq!(parse(&format!("Word:{LOGON}")), vec![Term::Exact(exact_key(LOGON))]);
        assert_eq!(parse(&format!("exact:{}", plain_form(LOGON))), vec![Term::Forms(vec![plain_form(LOGON)])]);
        assert_eq!(parse("exact:logon"), vec![Term::Latin(vec!["logon".into()])]);
        // A phrase: those words in order, accents aside.
        assert_eq!(
            parse("\"en arche\" lemma:logos"),
            vec![Term::Latin(vec!["en".into(), "arche".into()]), Term::Every("logos".into())]
        );
        let two = "lemma:\"\u{1F0C}\u{03C1}\u{03B5}\u{03B9}\u{03BF}\u{03C2} \u{03A0}\u{03AC}\u{03B3}\u{03BF}\u{03C2}\"";
        assert_eq!(parse(two).len(), 1);
        assert!(parse("  ").is_empty());
    }

    /// Searches the real TR each way. Skipped when the export isn't there.
    #[test]
    fn searches_the_tr() {
        use crate::core::modules::db::ModuleDb;
        use crate::core::integrity::manifest::sidecars;
        use crate::core::integrity::trust::Trust;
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
                    crate::core::integrity::keys::built_in_module_keys(),
                    vec![crate::core::integrity::keys::development_key()],
                ]
                .concat(),
            ),
        )
        .unwrap();
        let index = Connection::open_in_memory().unwrap();
        crate::core::search::index::build(&module, &index).unwrap();
        let conn = module.conn();
        let count = |search: &str| sids(conn, &index, search).unwrap().len();
        let lemmas = |search: &str| -> Vec<String> {
            let summary = describe(&index, search).unwrap();
            assert_eq!(summary.len(), 1, "{summary:?}");
            summary[0].lemmas.clone()
        };
        // Every form: the dictionary form, any other form of it, in Greek
        // or Latin letters, `lemma:`, and its Strong's number all agree.
        let every = count(LOGOS);
        assert!(every > 300, "logos {every}");
        for search in ["logos", "lemma:logos", "G3056", LOGON, "logon", &plain_form(LOGON)] {
            assert_eq!(count(search), every, "{search}");
        }
        assert_eq!(lemmas(LOGON), vec![LOGOS.to_string()]);
        assert_eq!(describe(&index, LOGON).unwrap()[0].kind, "every");
        // Exactly one form is fewer: with accents, without, in Latin.
        let one = count(&format!("exact:{LOGON}"));
        assert!(one > 0 && one < every, "{one}");
        assert_eq!(count(&format!("word:{LOGON}")), one);
        // Accents aside it's the same form here; in Latin letters o is
        // both omicron and omega, so λόγων (of words) comes too.
        assert_eq!(count(&format!("exact:{}", plain_form(LOGON))), one);
        assert!(count("exact:logon") > one);
        assert_eq!(describe(&index, "exact:logon").unwrap()[0].kind, "form");
        // A form two words share, accents aside: both, named; typed with
        // its accents, only the one spelled so.
        let autos = "\u{03B1}\u{1F50}\u{03C4}\u{03CC}\u{03C2}"; // αὐτός
        let houtos = "\u{03BF}\u{1F57}\u{03C4}\u{03BF}\u{03C2}"; // οὗτος
        let both = lemmas("\u{03B1}\u{03C5}\u{03C4}\u{03B7}"); // αυτη
        assert!(both.contains(&autos.to_string()) && both.contains(&houtos.to_string()), "{both:?}");
        assert_eq!(lemmas("\u{03B1}\u{1F55}\u{03C4}\u{03B7}"), vec![houtos.to_string()]); // αὕτη
        assert_eq!(lemmas("\u{03B1}\u{1F50}\u{03C4}\u{03AE}"), vec![autos.to_string()]); // αὐτή
        // John 1:1 has the phrase "en arche" and logos.
        let both = sids(conn, &index, "\"en arche\" logos").unwrap();
        assert!(both.contains(&"JHN 1:1".to_string()), "{both:?}");
        // The words to highlight in John 1:1: every form of logos there.
        let page = verses(conn, &index, LOGON, 0, 2000).unwrap();
        let john = page.iter().find(|v| v.verse.sid == "JHN 1:1").unwrap();
        assert_eq!(john.verse.matches.len(), 1, "{:?}", john.verse.matches);
        assert!(john.verse.matches[0].starts_with("\u{03BB}\u{03CC}\u{03B3}"));
        // Suggestions: typing "log" offers logos among the first.
        let offered = lemma_suggestions(&index, "log", 5).unwrap();
        assert!(offered.iter().any(|s| s.lemma == LOGOS), "{offered:?}");
        // A word not in the text, or nothing typed, finds nothing.
        assert_eq!(count("xyzzy"), 0);
        assert_eq!(describe(&index, "xyzzy").unwrap()[0].kind, "form");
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
