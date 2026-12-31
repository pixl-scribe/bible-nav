//! Reading by chapter, for infinite scrolling: whole chapters, the
//! paragraphs around a place, and the nearest verse a Bible has.

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

use super::notes::assign_note_starts;
use super::rows::{
    heading_from_row, verse_from_row, HeadingRow, VerseRow, HEADING_COLUMNS, VERSE_COLUMNS,
};
#[cfg(test)]
use crate::core::error::ModuleError;
use crate::core::error::Result;

/// One paragraph, with whatever it holds: verses, a heading, or nothing
/// (a blank `b` line between stanzas).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParagraphRow {
    pub id: i64,
    pub book_id: i64,
    pub chapter: i64,
    pub style: String,
    pub heading: Option<HeadingRow>,
    pub verses: Vec<VerseRow>,
}

/// The paragraphs around `center`, in reading order.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParagraphWindow {
    pub center: i64,
    pub paragraphs: Vec<ParagraphRow>,
}

/// One whole chapter, for infinite scrolling: its paragraphs in reading
/// order, each with its heading or verses. Paragraphs never cross chapters,
/// so both groupings (paragraph and verse) draw from this.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterText {
    /// The chapter's id, such as "GEN 1".
    pub sid: String,
    pub book_code: String,
    pub chapter: i64,
    pub paragraphs: Vec<ParagraphRow>,
}

/// The id of the paragraph that holds the verse with this sid.
#[cfg(test)]
pub fn paragraph_for_sid(conn: &Connection, sid: &str) -> Result<i64> {
    conn.query_row(
        "SELECT paragraph FROM verses WHERE sid = ?1",
        [sid],
        |row| row.get(0),
    )
    .optional()?
    .ok_or_else(|| ModuleError::NotFound(format!("verse {sid}")))
}

/// The paragraphs from `before` paragraphs ahead of `center` to `after`
/// paragraphs past it, with their verses and headings.
///
/// Paragraph ids have no gaps, so the window is exactly that range, clipped
/// at the start and end of the module.
pub fn paragraph_window(
    conn: &Connection,
    center: i64,
    before: u32,
    after: u32,
) -> Result<ParagraphWindow> {
    let from = (center - i64::from(before)).max(0);
    let to = center + i64::from(after);

    let mut paragraphs = Vec::new();
    {
        let mut statement = conn.prepare(
            "SELECT id, bookId, chapter, style FROM paragraphs
             WHERE id BETWEEN ?1 AND ?2 ORDER BY id",
        )?;
        let rows = statement.query_map(params![from, to], |row| {
            Ok(ParagraphRow {
                id: row.get(0)?,
                book_id: row.get(1)?,
                chapter: row.get(2)?,
                style: row.get(3)?,
                heading: None,
                verses: Vec::new(),
            })
        })?;
        for row in rows {
            paragraphs.push(row?);
        }
    }

    // Paragraph ids run in order from `from`, so a paragraph's position in
    // the list is its id minus `from`.
    let position = |paragraph: i64, paragraphs: &[ParagraphRow]| -> Option<usize> {
        let index = usize::try_from(paragraph - from).ok()?;
        (index < paragraphs.len()).then_some(index)
    };

    let mut statement = conn.prepare(&format!(
        "SELECT {VERSE_COLUMNS} FROM verses WHERE paragraph BETWEEN ?1 AND ?2 ORDER BY id"
    ))?;
    for verse in statement.query_map(params![from, to], verse_from_row)? {
        let verse = verse?;
        if let Some(index) = position(verse.paragraph, &paragraphs) {
            paragraphs[index].verses.push(verse);
        }
    }

    let mut statement = conn.prepare(&format!(
        "SELECT {HEADING_COLUMNS} FROM headings WHERE paragraph BETWEEN ?1 AND ?2 ORDER BY id"
    ))?;
    for heading in statement.query_map(params![from, to], heading_from_row)? {
        let heading = heading?;
        if let Some(index) = position(heading.paragraph, &paragraphs) {
            paragraphs[index].heading = Some(heading);
        }
    }

    assign_note_starts(
        conn,
        paragraphs
            .iter_mut()
            .flat_map(|paragraph| paragraph.verses.iter_mut()),
    )?;
    Ok(ParagraphWindow { center, paragraphs })
}

/// The verse to show for `sid` in this module: `sid` itself, or, if the
/// module lacks it, the nearest verse in the same chapter, else the
/// nearest chapter of the same book. `None` if the book isn't there. Used
/// when a reader switches Bibles, which may number verses differently.
pub fn nearest_sid(conn: &Connection, sid: &str) -> Result<Option<String>> {
    let Some((book, place)) = sid.split_once(' ') else {
        return Ok(None);
    };
    let (chapter, verse) = place.split_once(':').unwrap_or((place, "1"));
    let (Ok(chapter), Ok(verse)) = (chapter.parse::<i64>(), verse.parse::<i64>()) else {
        return Ok(None);
    };
    let found = conn
        .query_row(
            "SELECT v.sid FROM verses v JOIN books b ON b.id = v.bookId
             WHERE b.code = ?1
             ORDER BY abs(v.chapter - ?2), abs(v.nbr - ?3), v.nbr
             LIMIT 1",
            rusqlite::params![book, chapter, verse],
            |row| row.get(0),
        )
        .optional()?;
    Ok(found)
}

/// The chapter holding verse `sid` (or the nearest verse this module has),
/// or the chapter `offset` chapters after it (negative: before it), in the
/// module's book order. `None` past the first or last chapter, or if the
/// book isn't in the module.
pub fn chapter_at(conn: &Connection, sid: &str, offset: i32) -> Result<Option<ChapterText>> {
    let Some(start) = nearest_sid(conn, sid)? else {
        return Ok(None);
    };
    let (mut book_id, mut chapter): (i64, i64) = conn.query_row(
        "SELECT bookId, chapter FROM verses WHERE sid = ?1",
        [&start],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    // Step one chapter at a time; a reader asks for neighbours, so offsets
    // are small.
    let step = if offset < 0 {
        "SELECT bookId, nbr FROM chapters
         WHERE bookId < ?1 OR (bookId = ?1 AND nbr < ?2)
         ORDER BY bookId DESC, nbr DESC LIMIT 1"
    } else {
        "SELECT bookId, nbr FROM chapters
         WHERE bookId > ?1 OR (bookId = ?1 AND nbr > ?2)
         ORDER BY bookId, nbr LIMIT 1"
    };
    for _ in 0..offset.unsigned_abs() {
        let next: Option<(i64, i64)> = conn
            .query_row(step, params![book_id, chapter], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .optional()?;
        let Some(next) = next else {
            return Ok(None);
        };
        (book_id, chapter) = next;
    }
    chapter_text(conn, book_id, chapter).map(Some)
}

fn chapter_text(conn: &Connection, book_id: i64, chapter: i64) -> Result<ChapterText> {
    let (sid, book_code, first, last): (String, String, i64, i64) = conn.query_row(
        "SELECT c.sid, b.code, min(p.id), max(p.id)
         FROM chapters c JOIN books b ON b.id = c.bookId
         JOIN paragraphs p ON p.bookId = c.bookId AND p.chapter = c.nbr
         WHERE c.bookId = ?1 AND c.nbr = ?2",
        params![book_id, chapter],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
    )?;
    let after = u32::try_from(last - first).unwrap_or(0);
    let window = paragraph_window(conn, first, 0, after)?;
    Ok(ChapterText {
        sid,
        book_code,
        chapter,
        paragraphs: window.paragraphs,
    })
}
