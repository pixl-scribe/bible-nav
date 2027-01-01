//! Reads what a reader typed: one or more references ("John 3:16",
//! "Rom 5:8; 8:28", "Gen 1-3"), or else words to search for.
//!
//! It works in three steps. `lex` splits the text into words, numbers and
//! the punctuation that matters (`:` `.` `,` `;` `-`). `Reader` walks those
//! tokens and writes each reference as a `Part`: where it starts and, for a
//! range, where it ends, in the numbers typed. `resolve` then checks each
//! part against the KJV's chapter and verse counts and turns it into verse
//! ranges. Anything left over that isn't part of a reference (a word such
//! as "patience" in "job patience") makes the whole search a word search.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Serialize;

use super::books::{BOOKS, ORDINALS};
use super::versification::KJV_BOOKS;
use crate::bible::RefRange;

/// What a search is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Search {
    /// One place to read from: a verse, or the start of a chapter or a book
    /// ("John 3:16", "Gen 1", "Romans"), such as "JHN 3:16" or "GEN 1:1".
    Point { sid: String },
    /// Verses to show one by one, in the order typed ("John 3:16-18",
    /// "Rom 5:8; 8:28"). `shortened` lists the ranges that went past the end
    /// of their chapter or book, which were cut there ("John 3:36-40").
    Passages {
        ranges: Vec<RefRange>,
        shortened: Vec<Beyond>,
    },
    /// A reference to a chapter or verse the book doesn't have
    /// ("John 3:40": John 3 has 36 verses).
    Missing { beyond: Beyond },
    /// Words to search for: anything in quotes, or anything that isn't
    /// wholly references ("faith hope", "job patience"), as typed.
    Words { text: String },
}

/// A place past the end of its book or chapter: `chapter` of `book` when
/// `verse` is `None` (the book has `count` chapters), else that verse (the
/// chapter has `count` verses). The numbers are as typed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Beyond {
    /// The book's USX code, such as "JHN".
    pub book: String,
    pub chapter: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verse: Option<u32>,
    pub count: u32,
}

/// Reads a search: references, or words. Quotes always mean words, so
/// `"job"` is the word and `job` the book.
pub fn parse_search(input: &str) -> Search {
    if input.contains(['"', '\u{201C}', '\u{201D}']) {
        return Search::Words {
            text: input.trim().to_string(),
        };
    }
    let words = || Search::Words {
        text: input.to_string(),
    };
    let tokens = lex(input);
    let Some(parts) = Reader::new(&tokens).read() else {
        return words();
    };
    if parts.is_empty() {
        return words();
    }
    resolve(&parts)
}

// ---- Words, numbers and punctuation ----

#[derive(Debug, Clone, PartialEq)]
enum Kind {
    /// Letters, in lower case.
    Word(String),
    /// A number; one too large for `u32` counts as `u32::MAX`, which no book
    /// has, so it's reported as missing.
    Num(u32),
    Colon,
    Dot,
    Comma,
    Semi,
    Dash,
}

#[derive(Debug, Clone)]
struct Token {
    kind: Kind,
    /// Written right after the one before, with nothing between ("16a",
    /// "1john"), as opposed to after a space or punctuation.
    attached: bool,
}

fn lex(input: &str) -> Vec<Token> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut chars = input.chars().peekable();
    // Whether the next token would touch the one before it.
    let mut attached = false;
    while let Some(&c) = chars.peek() {
        let kind = if c.is_ascii_digit() {
            let mut value: u32 = 0;
            while let Some(&d) = chars.peek().filter(|d| d.is_ascii_digit()) {
                value = value
                    .saturating_mul(10)
                    .saturating_add(d.to_digit(10).unwrap_or(0));
                chars.next();
            }
            Kind::Num(value)
        } else if c.is_alphanumeric() {
            // Letters, or digits of other scripts (never read as numbers).
            let mut word = String::new();
            while let Some(&l) = chars
                .peek()
                .filter(|l| l.is_alphanumeric() && !l.is_ascii_digit())
            {
                word.extend(l.to_lowercase());
                chars.next();
            }
            Kind::Word(word)
        } else {
            chars.next();
            let kind = match c {
                ':' => Some(Kind::Colon),
                '.' => Some(Kind::Dot),
                ',' => Some(Kind::Comma),
                ';' => Some(Kind::Semi),
                // Hyphen, the hyphen and non-breaking hyphen, en and em
                // dashes, and the minus sign.
                '-' | '\u{2010}' | '\u{2011}' | '\u{2013}' | '\u{2014}' | '\u{2212}' => {
                    Some(Kind::Dash)
                }
                _ => None,
            };
            match kind {
                Some(kind) => kind,
                None => {
                    // Spaces, brackets and other marks separate tokens and
                    // are otherwise ignored.
                    attached = false;
                    continue;
                }
            }
        };
        let is_mark = matches!(
            kind,
            Kind::Colon | Kind::Dot | Kind::Comma | Kind::Semi | Kind::Dash
        );
        tokens.push(Token { kind, attached });
        // A mark separates what's on either side of it.
        attached = !is_mark;
    }
    tokens
}

// ---- Book names ----

/// Every book name, keyed by (the book's number, or 0, and its name with
/// single spaces), giving the book's index in `BOOKS`.
fn book_names() -> &'static HashMap<(u8, &'static str), usize> {
    static NAMES: OnceLock<HashMap<(u8, &'static str), usize>> = OnceLock::new();
    NAMES.get_or_init(|| {
        let mut names = HashMap::new();
        for (index, book) in BOOKS.iter().enumerate() {
            for name in book.names {
                names.insert((book.ordinal, *name), index);
            }
        }
        names
    })
}

/// The longest book name is three words ("song of solomon").
const MAX_NAME_WORDS: usize = 3;

fn is_single_chapter(book: usize) -> bool {
    KJV_BOOKS[book].1.len() == 1
}

// ---- Reading references ----

/// Words that may stand before a reference ("cf John 3:16").
const LEAD_WORDS: &[&str] = &["cf", "see"];
/// Words for "chapter" before a chapter number ("John chapter 3").
const CHAPTER_WORDS: &[&str] = &["chapter", "chapters", "chap", "ch"];
/// Words for "verse" before a verse number ("John 3 v 16").
const VERSE_WORDS: &[&str] = &["verse", "verses", "ver", "vs", "vv", "v"];
/// Letters for part of a verse ("16a"), ignored.
const PART_LETTERS: &[&str] = &["a", "b", "c", "d"];

/// A place as typed: a whole book (`chapter` is `None`), a whole chapter
/// (`verse` is `None`), or a verse.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Spec {
    book: usize,
    chapter: Option<u32>,
    verse: Option<u32>,
}

impl Spec {
    /// For putting a range in order: a whole book or chapter counts from
    /// its start.
    fn key(&self) -> (usize, u32, u32) {
        (
            self.book,
            self.chapter.unwrap_or(0),
            self.verse.unwrap_or(0),
        )
    }
}

/// How a part ends.
#[derive(Debug, Clone, Copy, PartialEq)]
enum End {
    /// Where it starts: one verse, chapter or book.
    Same,
    /// At another place ("John 3:16-18").
    At(Spec),
    /// "f": the verse after the first, if the chapter has one.
    NextVerse,
    /// "ff": the end of the chapter.
    RestOfChapter,
}

/// One reference: a place, or a range.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Part {
    start: Spec,
    end: End,
}

/// What came between the last reference and this one.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Separator {
    /// A comma, or "and": the same kind of number as before ("John 3:16,
    /// 18" is another verse, "Gen 1, 3" another chapter).
    Comma,
    /// A semicolon: a new chapter ("Rom 5:8; 8" is Romans 8).
    Semi,
}

struct Reader<'a> {
    tokens: &'a [Token],
    pos: usize,
    /// Whether the place just read was a number alone in a book of one
    /// chapter ("Jude 3", not "Jude 1:3"): see `finish`.
    bare_in_single: bool,
}

impl<'a> Reader<'a> {
    fn new(tokens: &'a [Token]) -> Self {
        Reader {
            tokens,
            pos: 0,
            bare_in_single: false,
        }
    }

    fn kind(&self, offset: usize) -> Option<&'a Kind> {
        self.tokens.get(self.pos + offset).map(|token| &token.kind)
    }

    fn token(&self, offset: usize) -> Option<&'a Token> {
        self.tokens.get(self.pos + offset)
    }

    fn word(&self, offset: usize) -> Option<&'a str> {
        match self.kind(offset) {
            Some(Kind::Word(word)) => Some(word.as_str()),
            _ => None,
        }
    }

    fn num(&self, offset: usize) -> Option<u32> {
        match self.kind(offset) {
            Some(Kind::Num(n)) => Some(*n),
            _ => None,
        }
    }

    fn word_in(&self, offset: usize, list: &[&str]) -> bool {
        self.word(offset).is_some_and(|word| list.contains(&word))
    }

    /// Every reference in the tokens, or `None` if anything is left that
    /// isn't part of one.
    fn read(mut self) -> Option<Vec<Part>> {
        let mut parts: Vec<Part> = Vec::new();
        let mut separator: Option<Separator> = None;
        while let Some(kind) = self.kind(0) {
            match kind {
                // A stray colon or full stop ("John 3:16.") changes nothing.
                Kind::Colon | Kind::Dot | Kind::Dash => self.pos += 1,
                Kind::Comma => {
                    self.pos += 1;
                    separator = separator.or(Some(Separator::Comma));
                }
                Kind::Semi => {
                    self.pos += 1;
                    separator = Some(Separator::Semi);
                }
                Kind::Word(word) if word == "and" && !parts.is_empty() => {
                    self.pos += 1;
                    separator = separator.or(Some(Separator::Comma));
                }
                Kind::Word(word) if LEAD_WORDS.contains(&word.as_str()) => self.pos += 1,
                _ => {
                    let start = if let Some(book) = self.book() {
                        self.place_in(book)
                    } else {
                        // A number goes on from the reference before it,
                        // after a comma or semicolon ("John 3:16, 18").
                        let (last, separator) = (parts.last()?, separator?);
                        self.num(0)?;
                        self.next_place(last, separator)
                    };
                    parts.push(self.finish(start));
                    separator = None;
                }
            }
        }
        Some(parts)
    }

    /// A book name at the reader's position: the book's index, with the
    /// reader moved past it.
    fn book(&mut self) -> Option<usize> {
        let names = book_names();
        // The number of a numbered book, if one is written here, and how
        // many tokens it takes ("1", "1st", "i", "first").
        let mut ordinal: Option<(u8, usize)> = None;
        if let Some(n) = self.num(0).filter(|n| (1..=3).contains(n)) {
            let n = n as u8;
            let suffix = ORDINALS[(n - 1) as usize].1[3].trim_start_matches(char::is_numeric);
            let takes = match self.token(1) {
                Some(Token {
                    kind: Kind::Word(word),
                    attached: true,
                }) if word == suffix => 2,
                _ => 1,
            };
            ordinal = Some((n, takes));
        } else if let Some(word) = self.word(0) {
            ordinal = ORDINALS
                .iter()
                .find(|(_, spellings)| spellings[1..3].contains(&word))
                .map(|(n, _)| (*n, 1));
        }
        // Try the numbered book first, then the name on its own ("i" isn't
        // a book, so "i john" can only be 1 John).
        let starts = ordinal.into_iter().chain([(0, 0)]);
        for (n, skip) in starts {
            let mut words: Vec<&str> = Vec::new();
            let mut best: Option<(usize, usize)> = None;
            for i in 0..MAX_NAME_WORDS {
                let Some(word) = self.word(skip + i) else {
                    break;
                };
                words.push(word);
                if let Some(&book) = names.get(&(n, words.join(" ").as_str())) {
                    best = Some((book, skip + i + 1));
                }
            }
            if let Some((book, takes)) = best {
                self.pos += takes;
                // "Gen." and "1 Cor." end with a full stop.
                if self.kind(0) == Some(&Kind::Dot) {
                    self.pos += 1;
                }
                return Some(book);
            }
        }
        None
    }

    /// After a number, the verse number that goes with it, if one is
    /// written ("3:16", "3.16", "3 v 16", "3 16").
    fn verse_after_chapter(&mut self) -> Option<u32> {
        let verse = match self.kind(0) {
            Some(Kind::Colon | Kind::Dot) => self.num(1).map(|n| (n, 2)),
            Some(Kind::Num(n)) => Some((*n, 1)),
            Some(Kind::Word(word)) if VERSE_WORDS.contains(&word.as_str()) => {
                self.num(1).map(|n| (n, 2))
            }
            _ => None,
        };
        let (n, takes) = verse?;
        self.pos += takes;
        Some(n)
    }

    /// Whether a verse number comes next, as `verse_after_chapter` reads it.
    fn verse_follows(&self) -> bool {
        match self.kind(0) {
            Some(Kind::Colon | Kind::Dot) => self.num(1).is_some(),
            Some(Kind::Num(_)) => true,
            Some(Kind::Word(word)) => VERSE_WORDS.contains(&word.as_str()) && self.num(1).is_some(),
            _ => false,
        }
    }

    fn skip_words(&mut self, list: &[&str]) {
        while self.word_in(0, list) {
            self.pos += 1;
        }
    }

    /// The place after a book name: the book, a chapter, or a verse.
    fn place_in(&mut self, book: usize) -> Spec {
        self.skip_words(CHAPTER_WORDS);
        self.bare_in_single = false;
        let Some(n) = self.num(0) else {
            return Spec {
                book,
                chapter: None,
                verse: None,
            };
        };
        self.pos += 1;
        self.number_place(book, n, |_| None)
    }

    /// A place given by the number `n` just read (and perhaps a verse
    /// number after it). `bare` says what `n` is when it stands alone,
    /// or `None` for a chapter.
    fn number_place(&mut self, book: usize, n: u32, bare: impl Fn(u32) -> Option<Spec>) -> Spec {
        self.bare_in_single = false;
        if let Some(verse) = self.verse_after_chapter() {
            return Spec {
                book,
                chapter: Some(n),
                verse: Some(verse),
            };
        }
        if is_single_chapter(book) {
            // In a book of one chapter a number alone is a verse ("Jude 3"),
            // but "Jude 1" on its own is the whole book (see `finish`).
            self.bare_in_single = true;
            return Spec {
                book,
                chapter: Some(1),
                verse: Some(n),
            };
        }
        bare(n).unwrap_or(Spec {
            book,
            chapter: Some(n),
            verse: None,
        })
    }

    /// A number that goes on from the last reference.
    fn next_place(&mut self, last: &Part, separator: Separator) -> Spec {
        let before = match last.end {
            End::At(spec) => spec,
            _ => last.start,
        };
        let n = self.num(0).unwrap_or(0);
        self.pos += 1;
        self.number_place(before.book, n, |n| match (separator, before.verse) {
            // After a comma, a verse follows a verse.
            (Separator::Comma, Some(_)) => Some(Spec {
                book: before.book,
                chapter: before.chapter,
                verse: Some(n),
            }),
            _ => None,
        })
    }

    /// The rest of a reference after its first place: letters for part of
    /// a verse, "f" or "ff", and a range.
    fn finish(&mut self, start: Spec) -> Part {
        let bare_in_single = self.bare_in_single;
        let mut end = End::Same;
        if start.verse.is_some() {
            self.skip_part_letters();
            if self.word_in(0, &["f"]) {
                self.pos += 1;
                end = End::NextVerse;
            } else if self.word_in(0, &["ff"]) {
                self.pos += 1;
                end = End::RestOfChapter;
            }
        }
        if end == End::Same && self.kind(0) == Some(&Kind::Dash) {
            self.pos += 1;
            if let Some(book) = self.book() {
                end = End::At(self.place_in(book));
            } else if let Some(n) = self.num(0) {
                self.pos += 1;
                // The number this one shortens: the start's chapter if a
                // verse follows ("22:3-7:24"), else its verse, or its
                // chapter in a range of chapters.
                let shortens = if self.verse_follows() {
                    start.chapter
                } else {
                    start.verse.or(start.chapter)
                };
                let n = shortens.map_or(n, |from| fill_in(from, n));
                end = End::At(self.number_place(start.book, n, |n| {
                    // "3:16-18" ends at a verse, "1-3" at a chapter.
                    start.verse.map(|_| Spec {
                        book: start.book,
                        chapter: start.chapter,
                        verse: Some(n),
                    })
                }));
                if let End::At(spec) = end {
                    if spec.verse.is_some() {
                        self.skip_part_letters();
                    }
                }
            }
            // A dash with nothing after it ("John 3:16-", while typing) is
            // left as a single place.
        }
        // "Jude 1" (or "Philemon 1") alone is the whole book: its one
        // chapter, as "Gen 1" is a chapter.
        if end == End::Same && bare_in_single && start.verse == Some(1) {
            return Part {
                start: Spec {
                    book: start.book,
                    chapter: Some(1),
                    verse: None,
                },
                end,
            };
        }
        Part { start, end }
    }

    /// "16a" and "16b" are all of verse 16.
    fn skip_part_letters(&mut self) {
        if let Some(Token {
            kind: Kind::Word(word),
            attached: true,
        }) = self.token(0)
        {
            if PART_LETTERS.contains(&word.as_str()) {
                self.pos += 1;
            }
        }
    }
}

/// A range's end written with fewer digits than its start takes the
/// start's first digits, as page numbers often are ("2:11-7" is 2:11-17,
/// "22:3-7:24" is 22:3-27:24), if that makes a later number; otherwise it's
/// the number as written, and the range is backwards ("Ps 119:176-1").
fn fill_in(from: u32, end: u32) -> u32 {
    let digits = |n: u32| n.checked_ilog10().map_or(1, |log| log + 1);
    let (from_digits, end_digits) = (digits(from), digits(end));
    if end_digits >= from_digits {
        return end;
    }
    let scale = 10u32.pow(end_digits);
    let filled = from / scale * scale + end;
    if filled > from {
        filled
    } else {
        end
    }
}

// ---- Checking places against the KJV's numbering ----

fn sid(book: usize, chapter: u32, verse: u32) -> String {
    format!("{} {chapter}:{verse}", BOOKS[book].code)
}

fn verse_counts(book: usize) -> &'static [u16] {
    KJV_BOOKS[book].1
}

fn beyond(book: usize, chapter: u32, verse: Option<u32>, count: usize) -> Beyond {
    Beyond {
        book: BOOKS[book].code.to_string(),
        chapter,
        verse,
        count: count as u32,
    }
}

/// Where a part starts: the first verse of a book or chapter, or the verse
/// typed. It must exist.
fn resolve_start(spec: Spec) -> Result<(u32, u32), Beyond> {
    let counts = verse_counts(spec.book);
    let chapter = spec.chapter.unwrap_or(1);
    if chapter == 0 || chapter as usize > counts.len() {
        return Err(beyond(spec.book, chapter, None, counts.len()));
    }
    let verses = counts[chapter as usize - 1] as usize;
    let verse = spec.verse.unwrap_or(1);
    if verse == 0 || verse as usize > verses {
        return Err(beyond(spec.book, chapter, Some(verse), verses));
    }
    Ok((chapter, verse))
}

/// Where a part ends: the last verse of a book or chapter, or the verse
/// typed. An end past the last chapter or verse is cut there, and said.
fn resolve_end(spec: Spec) -> Result<((u32, u32), Option<Beyond>), Beyond> {
    let counts = verse_counts(spec.book);
    let chapter = spec.chapter.unwrap_or(counts.len() as u32);
    if chapter == 0 {
        return Err(beyond(spec.book, chapter, None, counts.len()));
    }
    if chapter as usize > counts.len() {
        let last = counts.len() as u32;
        let place = (last, u32::from(counts[last as usize - 1]));
        return Ok((place, Some(beyond(spec.book, chapter, None, counts.len()))));
    }
    let verses = counts[chapter as usize - 1] as u32;
    match spec.verse {
        None => Ok(((chapter, verses), None)),
        Some(0) => Err(beyond(spec.book, chapter, Some(0), verses as usize)),
        Some(verse) if verse > verses => Ok((
            (chapter, verses),
            Some(beyond(spec.book, chapter, Some(verse), verses as usize)),
        )),
        Some(verse) => Ok(((chapter, verse), None)),
    }
}

/// One place on its own: a verse, or all of a chapter or a book.
fn place_range(spec: Spec) -> Result<(RefRange, Option<Beyond>), Beyond> {
    let from = resolve_start(spec)?;
    let (to, cut) = resolve_end(spec)?;
    let from_sid = sid(spec.book, from.0, from.1);
    let to_sid = sid(spec.book, to.0, to.1);
    let range = RefRange {
        to: (to_sid != from_sid).then_some(to_sid),
        from: from_sid,
    };
    Ok((range, cut))
}

fn resolve(parts: &[Part]) -> Search {
    // One place to read from: a single verse, chapter or book, as typed.
    if let [Part {
        start,
        end: End::Same,
    }] = parts
    {
        return match resolve_start(*start) {
            Ok((chapter, verse)) => Search::Point {
                sid: sid(start.book, chapter, verse),
            },
            Err(beyond) => Search::Missing { beyond },
        };
    }
    let mut ranges = Vec::new();
    let mut shortened = Vec::new();
    for part in parts {
        let (mut first, mut last) = match part.end {
            End::At(end) => (part.start, end),
            _ => (part.start, part.start),
        };
        if last.key() < first.key() {
            if last.book != first.book {
                // Backwards across books ("Phm 1:17 - Jon 2:1"): the two
                // places, as typed, never most of the Bible between them.
                for spec in [first, last] {
                    match place_range(spec) {
                        Ok((range, cut)) => {
                            ranges.push(range);
                            shortened.extend(cut);
                        }
                        Err(beyond) => return Search::Missing { beyond },
                    }
                }
                continue;
            }
            // Backwards within a book ("John 3:18-16") is read in order.
            std::mem::swap(&mut first, &mut last);
        }
        let from = match resolve_start(first) {
            Ok(place) => place,
            Err(beyond) => return Search::Missing { beyond },
        };
        let to = match part.end {
            End::NextVerse => {
                let verses = u32::from(verse_counts(first.book)[from.0 as usize - 1]);
                (from.0, (from.1 + 1).min(verses))
            }
            End::RestOfChapter => (
                from.0,
                u32::from(verse_counts(first.book)[from.0 as usize - 1]),
            ),
            _ => match resolve_end(last) {
                Ok((place, cut)) => {
                    shortened.extend(cut);
                    place
                }
                Err(beyond) => return Search::Missing { beyond },
            },
        };
        let from_sid = sid(first.book, from.0, from.1);
        let to_sid = sid(last.book, to.0, to.1);
        ranges.push(RefRange {
            to: (to_sid != from_sid).then_some(to_sid),
            from: from_sid,
        });
    }
    // A range of exactly one verse, one whole chapter or one whole book
    // ("Obad 1-1", "Titus 1-1", "Jas 3:1ff", "1 Cor 1-16") is a place to
    // read from, as the verse, chapter or book alone would be.
    if let ([RefRange { from, to }], true) = (ranges.as_slice(), shortened.is_empty()) {
        if to.as_ref().is_none_or(|to| is_whole(from, to)) {
            return Search::Point { sid: from.clone() };
        }
    }
    Search::Passages { ranges, shortened }
}

/// Whether `from` to `to` is exactly one whole chapter or one whole book.
fn is_whole(from: &str, to: &str) -> bool {
    let place = |sid: &str| -> Option<(usize, u32, u32)> {
        let (code, rest) = sid.split_once(' ')?;
        let (chapter, verse) = rest.split_once(':')?;
        let book = BOOKS.iter().position(|book| book.code == code)?;
        Some((book, chapter.parse().ok()?, verse.parse().ok()?))
    };
    let (Some((book, from_chapter, from_verse)), Some((to_book, to_chapter, to_verse))) =
        (place(from), place(to))
    else {
        return false;
    };
    let counts = verse_counts(book);
    let last_verse = |chapter: u32| u32::from(counts[chapter as usize - 1]);
    book == to_book
        && from_verse == 1
        && to_verse == last_verse(to_chapter)
        && (from_chapter == to_chapter
            || (from_chapter == 1 && to_chapter as usize == counts.len()))
}
