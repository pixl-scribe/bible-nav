//! What a Bible is: its name and details, its books, and how many verses
//! each chapter has.

use rusqlite::Connection;
use serde::Serialize;

use crate::core::error::Result;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModuleInfo {
    pub name: String,
    /// The short name for tabs and menus, such as "KJV": the module's own,
    /// or for modules made before it had one, guessed from the name.
    pub abbreviation: String,
    pub description: String,
    pub module_type: String,
    /// The module's id, such as "eng_kjv".
    pub fetch_id: Option<String>,
    pub language: String,
    pub language_code: String,
    pub license: String,
    pub version: String,
    pub format_version: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Book {
    pub id: i64,
    pub testament_code: Option<String>,
    pub name: String,
    pub code: String,
    pub header: String,
    pub toc1: String,
    pub toc2: String,
    pub toc3: String,
    pub mt1: String,
    pub mt2: Option<String>,
}

pub fn module_info(conn: &Connection) -> Result<ModuleInfo> {
    // Modules made before the abbreviation existed (such as eng_kjv 1.1.0)
    // don't have the column.
    let has_abbreviation: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM pragma_table_info('module') WHERE name = 'abbreviation')",
        [],
        |row| row.get(0),
    )?;
    let abbreviation = if has_abbreviation {
        "abbreviation"
    } else {
        "NULL"
    };
    let info = conn.query_row(
        &format!(
            "SELECT name, description, moduleType, fetchId, language, languageCode, license, version, formatVersion, {abbreviation}
             FROM module"
        ),
        [],
        |row| {
            let name: String = row.get(0)?;
            let abbreviation: Option<String> = row.get(9)?;
            Ok(ModuleInfo {
                abbreviation: abbreviation.unwrap_or_else(|| guess_abbreviation(&name)),
                name,
                description: row.get(1)?,
                module_type: row.get(2)?,
                fetch_id: row.get(3)?,
                language: row.get(4)?,
                language_code: row.get(5)?,
                license: row.get(6)?,
                version: row.get(7)?,
                format_version: row.get(8)?,
            })
        },
    )?;
    Ok(info)
}

/// An abbreviation for a module that has none: the capital initials of
/// its name, ignoring anything in brackets ("King James Version (1769)" is
/// "KJV"), or the whole name if that gives fewer than two.
pub fn guess_abbreviation(name: &str) -> String {
    let mut without_brackets = String::new();
    let mut depth = 0;
    for character in name.chars() {
        match character {
            '(' => depth += 1,
            ')' if depth > 0 => depth -= 1,
            _ if depth == 0 => without_brackets.push(character),
            _ => {}
        }
    }
    let initials: String = without_brackets
        .split_whitespace()
        .filter_map(|word| word.chars().next())
        .filter(|letter| letter.is_uppercase())
        .collect();
    if initials.chars().count() >= 2 {
        initials
    } else {
        name.trim().to_string()
    }
}

pub fn books(conn: &Connection) -> Result<Vec<Book>> {
    let mut statement = conn.prepare(
        "SELECT id, testamentCode, name, code, header, toc1, toc2, toc3, mt1, mt2
         FROM books ORDER BY id",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(Book {
            id: row.get(0)?,
            testament_code: row.get(1)?,
            name: row.get(2)?,
            code: row.get(3)?,
            header: row.get(4)?,
            toc1: row.get(5)?,
            toc2: row.get(6)?,
            toc3: row.get(7)?,
            mt1: row.get(8)?,
            mt2: row.get(9)?,
        })
    })?;
    // `collect` gathers the rows into a Vec, stopping at the first error.
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

/// One book's chapters, for stepping between chapters and for the
/// reference picker: `verses[0]` is how many verses chapter 1 has (its
/// highest verse number), and so on.
#[derive(Debug, Serialize)]
pub struct BookOutline {
    pub code: String,
    pub verses: Vec<u32>,
}

/// Every book in order, with the verse count of each of its chapters. One
/// small query: about 1,200 numbers for a whole Bible.
pub fn book_outline(conn: &Connection) -> Result<Vec<BookOutline>> {
    let mut statement = conn.prepare(
        "SELECT b.code, v.chapter, max(v.nbr)
         FROM verses v JOIN books b ON b.id = v.bookId
         GROUP BY v.bookId, v.chapter
         ORDER BY v.bookId, v.chapter",
    )?;
    let mut rows = statement.query([])?;
    let mut outline: Vec<BookOutline> = Vec::new();
    while let Some(row) = rows.next()? {
        let code: String = row.get(0)?;
        let verses: u32 = row.get(2)?;
        // Rows come grouped by book, so a new code starts a new book.
        match outline.last_mut() {
            Some(book) if book.code == code => book.verses.push(verses),
            _ => outline.push(BookOutline {
                code,
                verses: vec![verses],
            }),
        }
    }
    Ok(outline)
}

/// The testaments a Bible's books belong to, in book order: "OT", "NT", or
/// both. A Bible with only the New Testament (the TR) shows "NT" in menus,
/// and the reading pane says so where a book isn't there.
pub fn testaments(conn: &Connection) -> Result<Vec<String>> {
    let mut statement = conn.prepare(
        "SELECT testamentCode FROM books WHERE testamentCode IS NOT NULL
         GROUP BY testamentCode ORDER BY min(id)",
    )?;
    let rows = statement.query_map([], |row| row.get(0))?;
    Ok(rows.collect::<std::result::Result<_, _>>()?)
}
