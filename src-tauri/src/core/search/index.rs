//! Search indexes the app builds from a module's own word data
//! (docs/search-index.md): the Greek words made plain (no accents, lower
//! case), the same in Latin letters, and each word's lemma, Strong's
//! numbers and grammar code, as full-text indexes with one row per verse.
//!
//! An index is derived data, never trusted for text: it only says which
//! verses to read, and every result is read back from the signed module.
//! So it isn't signed, and lives outside the modules folder: in the app's
//! cache folder, named after the module's id, version and file hash, or,
//! for a portable copy, only in memory (nothing written to the computer).
//! It's rebuilt whenever its `meta` doesn't match the module or this app's
//! INDEX_FORMAT, and files for modules no longer in use are deleted.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use rusqlite::{params, Connection, OpenFlags, OptionalExtension};
use serde_json::Value;
use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

use crate::core::modules::db::ModuleDb;
use crate::core::error::{ModuleError, Result};
use crate::core::lexicon::normalize_strong;

/// The layout of the index files this app builds. Increase it whenever the
/// tables or the word rules change, so older files are rebuilt.
pub const INDEX_FORMAT: i64 = 2;

/// Index files end with this; only such files are ever deleted.
const SUFFIX: &str = ".search.db";

const FINAL_SIGMA: char = '\u{03C2}';
const SIGMA: char = '\u{03C3}';

/// A word made plain for searching: its letters without accents,
/// breathings, iota subscript or diaeresis (Unicode decomposition, then
/// combining marks dropped), anything that isn't a letter dropped, in lower
/// case, final sigma as sigma. "Ἐφεσίνης" is "εφεσινησ".
pub fn plain_form(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.nfd() {
        if is_combining_mark(c) || !c.is_alphabetic() {
            continue;
        }
        for lower in c.to_lowercase() {
            out.push(if lower == FINAL_SIGMA { SIGMA } else { lower });
        }
    }
    out
}

/// A plain Greek form in Latin letters, the key typed transliterations are
/// matched by: long and short vowels alike (eta e, omega o), theta th, phi
/// ph, chi ch, psi ps, upsilon u, and gamma before gamma, kappa, xi or chi
/// as n ("αγγελοσ" is "angelos"). Letters with no key (stigma) are left out.
pub fn latin_key(plain: &str) -> String {
    let letters: Vec<char> = plain.chars().collect();
    let mut out = String::with_capacity(plain.len());
    for (i, &c) in letters.iter().enumerate() {
        let next = letters.get(i + 1).copied();
        out.push_str(match c {
            '\u{03B3}' if matches!(next, Some('\u{03B3}' | '\u{03BA}' | '\u{03BE}' | '\u{03C7}')) => {
                "n"
            }
            '\u{03B1}' => "a",
            '\u{03B2}' => "b",
            '\u{03B3}' => "g",
            '\u{03B4}' => "d",
            '\u{03B5}' | '\u{03B7}' => "e",
            '\u{03B6}' => "z",
            '\u{03B8}' => "th",
            '\u{03B9}' => "i",
            '\u{03BA}' => "k",
            '\u{03BB}' => "l",
            '\u{03BC}' => "m",
            '\u{03BD}' => "n",
            '\u{03BE}' => "x",
            '\u{03BF}' | '\u{03C9}' => "o",
            '\u{03C0}' => "p",
            '\u{03C1}' => "r",
            '\u{03C3}' => "s",
            '\u{03C4}' => "t",
            '\u{03C5}' => "u",
            '\u{03C6}' => "ph",
            '\u{03C7}' => "ch",
            '\u{03C8}' => "ps",
            _ => "",
        });
    }
    out
}

/// A word typed in Latin letters, as a key: accents and macrons off, lower
/// case; kh as ch, f as ph, y as u, c as k (but ch stays); an h not after
/// t, p or c dropped (rough breathing, rh); g before g, k, x or ch as n.
/// "Rhēma" is "rema", "aggelos" "angelos", "psyche" "psuche".
pub fn typed_latin_key(word: &str) -> String {
    let letters: String = word
        .nfd()
        .filter(|c| !is_combining_mark(*c) && c.is_alphabetic())
        .flat_map(char::to_lowercase)
        .collect();
    let spelled = letters
        .replace("kh", "ch")
        .replace('f', "ph")
        .replace('y', "u");
    let chars: Vec<char> = spelled.chars().collect();
    let mut out = String::with_capacity(chars.len());
    for (i, &c) in chars.iter().enumerate() {
        let before = if i > 0 { Some(chars[i - 1]) } else { None };
        let next = chars.get(i + 1).copied();
        match c {
            'c' if next != Some('h') => out.push('k'),
            'h' if !matches!(before, Some('t' | 'p' | 'c')) => {}
            'g' if matches!(next, Some('g' | 'k' | 'x'))
                || (next == Some('c') && chars.get(i + 2) == Some(&'h')) =>
            {
                out.push('n')
            }
            _ => out.push(c),
        }
    }
    out
}

/// Whether every letter typed is a plain Latin letter (accents aside), so a
/// search in a Greek Bible means a transliteration.
pub fn is_latin(text: &str) -> bool {
    let mut any = false;
    for c in text.nfd() {
        if is_combining_mark(c) || !c.is_alphabetic() {
            continue;
        }
        if !c.is_ascii_alphabetic() {
            return false;
        }
        any = true;
    }
    any
}

/// A word of a verse as stored: its text and data.
struct Word {
    txt: String,
    strong: String,
    lemma: Option<String>,
    morph: Option<String>,
}

/// A verse's words in reading order, footnotes left out.
fn words_of(items: &[Value], out: &mut Vec<Word>) {
    for item in items {
        let Some(object) = item.as_object() else {
            continue;
        };
        let style = object.get("style").and_then(Value::as_str).unwrap_or("");
        if style == "f" {
            continue;
        }
        if style == "w" {
            let text = |key: &str| object.get(key).and_then(Value::as_str).map(str::to_string);
            out.push(Word {
                txt: text("txt").unwrap_or_default(),
                strong: text("strong").unwrap_or_default(),
                lemma: text("lemma"),
                morph: text("morph"),
            });
        } else if let Some(children) = object.get("children").and_then(Value::as_array) {
            words_of(children, out);
        }
    }
}

/// A word's parts: one per Strong's number, with that number's lemma and
/// grammar code where the word gives one per number (lemmas separated by
/// spaces, codes by `+`), else the word's whole lemma and code. Ἄρειος
/// Πάγος is one name with one number; πρῶτον's two numbers are two possible
/// readings, given with its two parsings.
fn parts(word: &Word) -> Vec<(String, Option<String>, Option<String>)> {
    let numbers: Vec<&str> = word.strong.split_whitespace().collect();
    let lemmas: Option<Vec<&str>> = word.lemma.as_deref().map(|l| l.split(' ').collect());
    let morphs: Option<Vec<&str>> = word.morph.as_deref().map(|m| m.split('+').collect());
    numbers
        .iter()
        .enumerate()
        .map(|(i, number)| {
            let pick = |list: &Option<Vec<&str>>, whole: &Option<String>| match list {
                Some(list) if list.len() == numbers.len() => Some(list[i].to_string()),
                _ => whole.clone(),
            };
            (
                number.to_string(),
                pick(&lemmas, &word.lemma),
                pick(&morphs, &word.morph),
            )
        })
        .collect()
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

/// Whether a module can have a search index: a Bible in a language whose
/// word rules this app knows (Greek), whose words carry their data.
pub fn supported(module: &ModuleDb) -> Result<bool> {
    let language: Option<String> = module
        .conn()
        .query_row("SELECT languageCode FROM module", [], |row| row.get(0))
        .optional()?;
    Ok(module.kind() == crate::core::integrity::manifest::ModuleKind::Bible && language.as_deref() == Some("grc"))
}

/// Writes the index of `module` into the empty database `target`.
pub fn build(module: &ModuleDb, target: &Connection) -> Result<()> {
    if !supported(module)? {
        return Err(ModuleError::Unsupported(
            "search indexes are built only for Greek Bibles so far".into(),
        ));
    }
    target.execute_batch(
        "CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;
         CREATE TABLE lemmas (
           id INTEGER PRIMARY KEY,
           lemma TEXT NOT NULL UNIQUE,
           plainForm TEXT NOT NULL,
           latinKey TEXT NOT NULL,
           verses INTEGER NOT NULL
         );
         CREATE INDEX lemmas_plain ON lemmas (plainForm);
         CREATE INDEX lemmas_latin ON lemmas (latinKey);
         CREATE TABLE form_lemmas (
           exactKey TEXT NOT NULL,
           plainForm TEXT NOT NULL,
           latinKey TEXT NOT NULL,
           lemmaId INTEGER NOT NULL,
           PRIMARY KEY (exactKey, lemmaId)
         ) WITHOUT ROWID;
         CREATE INDEX form_lemmas_plain ON form_lemmas (plainForm);
         CREATE INDEX form_lemmas_latin ON form_lemmas (latinKey);
         CREATE TABLE morphs (id INTEGER PRIMARY KEY, morph TEXT NOT NULL UNIQUE);
         CREATE VIRTUAL TABLE forms_fts USING fts5(t, content='', tokenize='unicode61 remove_diacritics 0');
         CREATE VIRTUAL TABLE latin_fts USING fts5(t, content='', tokenize='unicode61 remove_diacritics 0');
         CREATE VIRTUAL TABLE lemmas_fts USING fts5(t, content='', tokenize='unicode61 remove_diacritics 0');
         CREATE VIRTUAL TABLE strongs_fts USING fts5(t, content='', tokenize='unicode61 remove_diacritics 0');
         CREATE VIRTUAL TABLE morphs_fts USING fts5(t, content='', tokenize='unicode61 remove_diacritics 0');
         CREATE VIRTUAL TABLE forms_vocab USING fts5vocab(forms_fts, row);
         CREATE VIRTUAL TABLE latin_vocab USING fts5vocab(latin_fts, row);",
    )?;
    let tx = target.unchecked_transaction()?;
    {
        let mut lemma_ids: HashMap<String, (i64, i64, i64)> = HashMap::new(); // lemma -> (id, verses, last verse)
        let mut lemma_order: Vec<String> = Vec::new();
        let mut morph_ids: HashMap<String, i64> = HashMap::new();
        // Each spelling (exact key) and the one lemma its word has, for a
        // typed form to find its dictionary form. Words whose parts have
        // two lemmas (διατί: διά + τίς) aren't listed: a form leads to
        // every form of one word, never of two.
        let mut form_lemmas: HashSet<(String, i64)> = HashSet::new();
        let mut insert_morph = tx.prepare("INSERT INTO morphs (id, morph) VALUES (?1, ?2)")?;
        let mut inserts = ["forms_fts", "latin_fts", "lemmas_fts", "strongs_fts", "morphs_fts"]
            .map(|table| format!("INSERT INTO {table} (rowid, t) VALUES (?1, ?2)"));
        let mut statements = Vec::new();
        for sql in inserts.iter_mut() {
            statements.push(tx.prepare(sql)?);
        }
        let mut verses = module
            .conn()
            .prepare("SELECT id, children FROM verses ORDER BY id")?;
        let mut rows = verses.query([])?;
        while let Some(row) = rows.next()? {
            let verse_id: i64 = row.get(0)?;
            let children: String = row.get(1)?;
            let items: Vec<Value> = serde_json::from_str(&children)
                .map_err(|e| ModuleError::Unsupported(format!("verse {verse_id}: {e}")))?;
            let mut words = Vec::new();
            words_of(&items, &mut words);
            if words.is_empty() {
                continue;
            }
            let mut tokens: [Vec<String>; 5] = Default::default();
            for word in &words {
                let plain = plain_form(&word.txt);
                tokens[1].push(latin_key(&plain));
                tokens[0].push(plain);
                let mut seen_lemmas = HashSet::new();
                for (strong, lemma, morph) in parts(word) {
                    if let Some(number) = normalize_strong(&strong) {
                        tokens[3].push(number.to_lowercase());
                    }
                    if let Some(lemma) = lemma {
                        let next_id = lemma_ids.len() as i64 + 1;
                        let entry = lemma_ids.entry(lemma.clone()).or_insert_with(|| {
                            lemma_order.push(lemma.clone());
                            (next_id, 0, 0)
                        });
                        if entry.2 != verse_id {
                            entry.1 += 1;
                            entry.2 = verse_id;
                        }
                        if seen_lemmas.insert(entry.0) {
                            tokens[2].push(format!("l{}", entry.0));
                        }
                    }
                    if let Some(morph) = morph {
                        let next_id = morph_ids.len() as i64 + 1;
                        let id = *morph_ids.entry(morph.clone()).or_insert_with(|| next_id);
                        if id == next_id {
                            insert_morph.execute(params![id, morph])?;
                        }
                        tokens[4].push(format!("m{id}"));
                    }
                }
                if seen_lemmas.len() == 1 {
                    if let Some(&id) = seen_lemmas.iter().next() {
                        form_lemmas.insert((exact_key(&word.txt), id));
                    }
                }
            }
            for (statement, list) in statements.iter_mut().zip(tokens.iter()) {
                statement.execute(params![verse_id, list.join(" ")])?;
            }
        }
        let mut insert_lemma = tx.prepare(
            "INSERT INTO lemmas (id, lemma, plainForm, latinKey, verses) VALUES (?1, ?2, ?3, ?4, ?5)",
        )?;
        for lemma in &lemma_order {
            let (id, verses, _) = lemma_ids[lemma];
            let plain = plain_form(lemma);
            insert_lemma.execute(params![id, lemma, plain, latin_key(&plain), verses])?;
        }
        let mut insert_form = tx.prepare(
            "INSERT INTO form_lemmas (exactKey, plainForm, latinKey, lemmaId) VALUES (?1, ?2, ?3, ?4)",
        )?;
        for (key, id) in &form_lemmas {
            let plain = plain_form(key);
            insert_form.execute(params![key, plain, latin_key(&plain), id])?;
        }
        let mut insert_meta = tx.prepare("INSERT INTO meta (key, value) VALUES (?1, ?2)")?;
        for (key, value) in [
            ("indexFormat", INDEX_FORMAT.to_string()),
            ("moduleId", module.id().to_string()),
            ("moduleVersion", module.version().to_string()),
            ("moduleSha256", module.file_sha256().to_string()),
            ("languageCode", "grc".to_string()),
        ] {
            insert_meta.execute(params![key, value])?;
        }
    }
    tx.commit()?;
    Ok(())
}

/// Whether an index was built from exactly this module, by this app's
/// index format.
fn matches(index: &Connection, module: &ModuleDb) -> bool {
    let value = |key: &str| -> Option<String> {
        index
            .query_row("SELECT value FROM meta WHERE key = ?1", [key], |row| row.get(0))
            .ok()
    };
    value("indexFormat") == Some(INDEX_FORMAT.to_string())
        && value("moduleSha256").as_deref() == Some(module.file_sha256())
}

/// The index file's name: "grc_scrivener-1.0.0-7a7914d487035dd5.search.db".
pub fn file_name(module: &ModuleDb) -> Result<String> {
    let safe = |text: &str| {
        !text.is_empty()
            && text
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
    };
    let sha = module.file_sha256();
    if !safe(module.id()) || !safe(module.version()) || sha.len() < 16 {
        return Err(ModuleError::Unsupported("a module name unfit for a file name".into()));
    }
    Ok(format!("{}-{}-{}{SUFFIX}", module.id(), module.version(), &sha[..16]))
}

/// The search indexes of the modules in use, one per module, shared by
/// every command (`app.manage`).
#[derive(Default)]
pub struct SearchIndexes {
    inner: Mutex<Inner>,
}

#[derive(Default)]
struct Inner {
    /// Where index files are kept; None for a portable copy, whose indexes
    /// live only in memory.
    folder: Option<PathBuf>,
    /// Open indexes by module file SHA-256.
    open: HashMap<String, Arc<Mutex<Connection>>>,
}

impl SearchIndexes {
    fn lock(&self) -> Result<MutexGuard<'_, Inner>> {
        self.inner
            .lock()
            .map_err(|_| ModuleError::Task("the search indexes are unusable after an earlier failure".into()))
    }

    /// Where to keep index files: the app's cache folder, or None to keep
    /// them only in memory (a portable copy). Forgets open indexes if it
    /// changes; the folder is set again at every rescan, usually the same.
    pub fn set_folder(&self, folder: Option<PathBuf>) -> Result<()> {
        let mut inner = self.lock()?;
        if inner.folder != folder {
            inner.folder = folder;
            inner.open.clear();
        }
        Ok(())
    }

    /// The index of `module`, opened from its file if that matches the
    /// module, else built (in memory for a portable copy).
    pub fn get(&self, module: &ModuleDb) -> Result<Arc<Mutex<Connection>>> {
        let mut inner = self.lock()?;
        if let Some(index) = inner.open.get(module.file_sha256()) {
            return Ok(index.clone());
        }
        let conn = match inner.folder.clone() {
            Some(folder) => open_or_build_file(&folder, module)?,
            None => {
                let conn = Connection::open_in_memory()?;
                build(module, &conn)?;
                conn
            }
        };
        let index = Arc::new(Mutex::new(conn));
        inner
            .open
            .insert(module.file_sha256().to_string(), index.clone());
        Ok(index)
    }

    /// Deletes index files, and forgets open indexes, that don't belong to
    /// one of the modules in use (`keep`: their file names and hashes).
    pub fn clean_up(&self, keep: &[(String, String)]) -> Result<()> {
        let mut inner = self.lock()?;
        let names: HashSet<&str> = keep.iter().map(|(name, _)| name.as_str()).collect();
        let hashes: HashSet<&str> = keep.iter().map(|(_, sha)| sha.as_str()).collect();
        inner.open.retain(|sha, _| hashes.contains(sha.as_str()));
        if let Some(folder) = &inner.folder {
            remove_unused(folder, &names)?;
        }
        Ok(())
    }
}

/// Opens the module's index file if it was built from this module by this
/// index format; otherwise builds it under a temporary name and renames it
/// into place, so a half-built file is never used.
fn open_or_build_file(folder: &Path, module: &ModuleDb) -> Result<Connection> {
    let path = folder.join(file_name(module)?);
    if path.exists() {
        if let Ok(conn) = open_read_only(&path) {
            if matches(&conn, module) {
                return Ok(conn);
            }
        }
    }
    fs::create_dir_all(folder)?;
    let temporary = folder.join(format!(
        "{}.tmp-{}",
        file_name(module)?,
        std::process::id()
    ));
    let _ = fs::remove_file(&temporary);
    {
        let conn = Connection::open(&temporary)?;
        build(module, &conn)?;
        conn.execute_batch("VACUUM")?;
    }
    fs::rename(&temporary, &path)?;
    open_read_only(&path)
}

fn open_read_only(path: &Path) -> Result<Connection> {
    Ok(Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?)
}

/// Deletes this app's index files (and leftover temporary ones) in
/// `folder` whose names aren't in `keep`. Nothing else is touched.
fn remove_unused(folder: &Path, keep: &HashSet<&str>) -> Result<()> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let ours = name.ends_with(SUFFIX) || name.contains(&format!("{SUFFIX}.tmp-"));
        if ours && !keep.contains(name.as_str()) && entry.path().is_file() {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::integrity::manifest::sidecars;
    use crate::core::integrity::trust::Trust;

    #[derive(serde::Deserialize)]
    struct Vectors {
        words: Vec<WordCase>,
        typed: Vec<TypedCase>,
    }
    #[derive(serde::Deserialize)]
    struct WordCase {
        word: String,
        plain: String,
        latin: String,
    }
    #[derive(serde::Deserialize)]
    struct TypedCase {
        typed: String,
        key: String,
    }

    /// The shared cases, worked out by an independent Python script from
    /// real TR words (test-vectors/search-forms/make-vectors.py).
    #[test]
    fn word_rules_match_the_test_vectors() {
        let text = include_str!("../../../test-vectors/search-forms/search-forms.json");
        let vectors: Vectors = serde_json::from_str(text).unwrap();
        assert!(vectors.words.len() >= 15);
        for case in &vectors.words {
            assert_eq!(plain_form(&case.word), case.plain, "plain form of {}", case.word);
            assert_eq!(latin_key(&case.plain), case.latin, "Latin key of {}", case.word);
        }
        for case in &vectors.typed {
            assert_eq!(typed_latin_key(&case.typed), case.key, "typed {}", case.typed);
        }
    }

    #[test]
    fn latin_is_told_from_greek() {
        assert!(is_latin("logos"));
        assert!(is_latin("Rhēma"));
        assert!(!is_latin("\u{03BB}\u{03CC}\u{03B3}\u{03BF}\u{03C2}"));
        assert!(!is_latin("123"));
    }

    fn scrivener() -> Option<ModuleDb> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../bible-nav-modules/exports/grc_scrivener-1.0.0.db");
        if !path.exists() {
            eprintln!("skipped: no grc_scrivener export");
            return None;
        }
        Some(
            ModuleDb::open_checked(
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
            .unwrap(),
        )
    }

    fn verses(index: &Connection, table: &str, query: &str) -> i64 {
        index
            .query_row(
                &format!("SELECT count(*) FROM {table} WHERE {table} MATCH ?1"),
                [query],
                |row| row.get(0),
            )
            .unwrap()
    }

    /// Builds the TR's index and searches it each way. Skipped when the
    /// export isn't there.
    #[test]
    fn builds_and_searches_the_tr() {
        let Some(module) = scrivener() else { return };
        let index = Connection::open_in_memory().unwrap();
        build(&module, &index).unwrap();
        assert!(matches(&index, &module));
        // Every verse has words.
        let rows: i64 = index
            .query_row("SELECT count(*) FROM forms_vocab WHERE term = ?1", [plain_form("\u{03BB}\u{03CC}\u{03B3}\u{03BF}\u{03C2}")], |row| row.get(0))
            .unwrap();
        assert_eq!(rows, 1);
        // logos: the plain form, the Latin key and the lemma find verses.
        let form = verses(&index, "forms_fts", &plain_form("\u{03BB}\u{03CC}\u{03B3}\u{03BF}\u{03C2}"));
        let latin = verses(&index, "latin_fts", &typed_latin_key("logos"));
        assert!(form > 0 && form == latin, "form {form}, latin {latin}");
        let (id, count): (i64, i64) = index
            .query_row(
                "SELECT id, verses FROM lemmas WHERE latinKey = 'logos'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(verses(&index, "lemmas_fts", &format!("l{id}")), count);
        assert!(count > form, "every form of logos is more than the one form");
        // Strong's G3056 is logos too.
        assert_eq!(verses(&index, "strongs_fts", "g3056"), count);
        // A phrase: "en arche" (John 1:1 and more).
        assert!(verses(&index, "latin_fts", "\"en arche\"") >= 1);
    }

    /// How long building the TR's index takes, and how big it is:
    /// `cargo test --release --lib time_tr_index -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn time_tr_index() {
        let Some(module) = scrivener() else { return };
        let folder = tempfile::tempdir().unwrap();
        let start = std::time::Instant::now();
        open_or_build_file(folder.path(), &module).unwrap();
        let size = fs::metadata(folder.path().join(file_name(&module).unwrap()))
            .unwrap()
            .len();
        eprintln!("built in {:?}, {} bytes", start.elapsed(), size);
    }

    #[test]
    fn index_files_are_reused_rebuilt_and_cleaned_up() {
        let Some(module) = scrivener() else { return };
        let folder = tempfile::tempdir().unwrap();
        let indexes = SearchIndexes::default();
        indexes.set_folder(Some(folder.path().to_path_buf())).unwrap();
        indexes.get(&module).unwrap();
        let name = file_name(&module).unwrap();
        let path = folder.path().join(&name);
        assert!(path.exists());
        // A stray index of another module, and a leftover temporary file,
        // are deleted; a file that isn't ours is left alone.
        fs::write(folder.path().join("old-1.0.0-0000000000000000.search.db"), b"x").unwrap();
        fs::write(folder.path().join(format!("{name}.tmp-1")), b"x").unwrap();
        fs::write(folder.path().join("notes.txt"), b"x").unwrap();
        indexes
            .clean_up(&[(name.clone(), module.file_sha256().to_string())])
            .unwrap();
        let mut left: Vec<String> = fs::read_dir(folder.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();
        assert_eq!(left, vec![name.clone(), "notes.txt".to_string()]);
        // A damaged file is rebuilt when next opened.
        indexes.set_folder(None).unwrap();
        indexes.set_folder(Some(folder.path().to_path_buf())).unwrap();
        fs::write(&path, b"not a database").unwrap();
        let index = indexes.get(&module).unwrap();
        assert!(matches(&index.lock().unwrap(), &module));
    }
}
