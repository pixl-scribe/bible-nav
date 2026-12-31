//! The verse and heading rows every Bible query returns, and the helpers
//! that read them.

use rusqlite::{params, Connection, Row};
use serde::Serialize;

use crate::core::error::Result;

// `#[derive(Serialize)]` generates the code that turns these structs into
// JSON for the page. `rename_all = "camelCase"` makes `book_id` arrive as
// `bookId`, matching TypeScript naming.

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VerseRow {
    pub id: i64,
    pub book_id: i64,
    pub chapter: i64,
    pub nbr: i64,
    pub paragraph: i64,
    pub sid: String,
    /// The verse's inline content as stored: a JSON array.
    pub children: String,
    /// How many footnotes come before this verse in its chapter, so the
    /// page can letter them (a, b, ... restarting each chapter) even when
    /// the loaded text starts partway through a chapter.
    pub note_start: u32,
    /// Headings shown just before this verse, such as a Psalm title before
    /// verse 1. Filled in for verse-by-verse text (verse windows and
    /// reference results); paragraph windows carry headings as paragraphs.
    pub headings_before: Vec<HeadingRow>,
    /// Headings shown just after this verse, such as an epistle's closing
    /// note after its last verse.
    pub headings_after: Vec<HeadingRow>,
    /// For a word search, the words in this verse that matched, as written
    /// (stemming means they can differ from what was typed: "covenants"
    /// for "covenant"), so the page can highlight them. Left out otherwise.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub matches: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HeadingRow {
    pub id: i64,
    pub book_id: i64,
    pub chapter: i64,
    pub paragraph: i64,
    /// Show this heading before the verse whose id is `after_verse_id + 1`.
    pub after_verse_id: i64,
    pub style: String,
    /// The heading's inline content as stored: a JSON array.
    pub children: String,
}

pub(crate) const VERSE_COLUMNS: &str = "id, bookId, chapter, nbr, paragraph, sid, children";

pub(super) const HEADING_COLUMNS: &str =
    "id, bookId, chapter, paragraph, afterVerseId, style, children";

pub(crate) fn verse_from_row(row: &Row) -> rusqlite::Result<VerseRow> {
    Ok(VerseRow {
        id: row.get(0)?,
        book_id: row.get(1)?,
        chapter: row.get(2)?,
        nbr: row.get(3)?,
        paragraph: row.get(4)?,
        sid: row.get(5)?,
        children: row.get(6)?,
        note_start: 0,
        headings_before: Vec::new(),
        headings_after: Vec::new(),
        matches: Vec::new(),
    })
}

/// Gives each verse the headings shown just before or after it.
///
/// A heading's `afterVerseId` is the verse it follows in the module, which
/// may be in an earlier chapter: a Psalm title follows the previous psalm's
/// last verse. So a heading goes before the next verse if that verse is in
/// the heading's own chapter (a Psalm title before verse 1), and otherwise
/// after the verse it follows (an epistle's closing note after its last
/// verse). Verses may be any selection, such as reference results with gaps.
pub(crate) fn attach_headings(conn: &Connection, verses: &mut [VerseRow]) -> Result<()> {
    let (Some(first), Some(last)) = (
        verses.iter().map(|verse| verse.id).min(),
        verses.iter().map(|verse| verse.id).max(),
    ) else {
        return Ok(());
    };
    // Where each verse is in `verses`, by verse id.
    let index: std::collections::HashMap<i64, usize> = verses
        .iter()
        .enumerate()
        .map(|(position, verse)| (verse.id, position))
        .collect();
    let in_chapter = |verse: &VerseRow, heading: &HeadingRow| {
        verse.book_id == heading.book_id && verse.chapter == heading.chapter
    };

    let mut statement = conn.prepare(&format!(
        "SELECT {HEADING_COLUMNS} FROM headings WHERE afterVerseId BETWEEN ?1 AND ?2 ORDER BY id"
    ))?;
    let headings = statement
        .query_map(params![first - 1, last], heading_from_row)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for heading in headings {
        let next = index.get(&(heading.after_verse_id + 1)).copied();
        let previous = index.get(&heading.after_verse_id).copied();
        if let Some(position) = next.filter(|&p| in_chapter(&verses[p], &heading)) {
            verses[position].headings_before.push(heading);
        } else if let Some(position) = previous.filter(|&p| in_chapter(&verses[p], &heading)) {
            verses[position].headings_after.push(heading);
        }
    }
    Ok(())
}

pub(super) fn heading_from_row(row: &Row) -> rusqlite::Result<HeadingRow> {
    Ok(HeadingRow {
        id: row.get(0)?,
        book_id: row.get(1)?,
        chapter: row.get(2)?,
        paragraph: row.get(3)?,
        after_verse_id: row.get(4)?,
        style: row.get(5)?,
        children: row.get(6)?,
    })
}
