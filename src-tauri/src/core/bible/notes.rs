//! Footnotes: counting them so the page can letter them (a, b, ...
//! restarting each chapter), and the verses the Notes tab lists.

use rusqlite::{params, Connection, OptionalExtension};

use super::rows::{verse_from_row, VerseRow, VERSE_COLUMNS};
use crate::core::error::{ModuleError, Result};

/// Counts the footnotes in stored verse content (a JSON array).
pub fn count_notes(children: &str) -> u32 {
    fn count(value: &serde_json::Value) -> u32 {
        match value {
            serde_json::Value::Array(items) => items.iter().map(count).sum(),
            serde_json::Value::Object(item) => {
                if item.get("style").and_then(|style| style.as_str()) == Some("f") {
                    1
                } else {
                    item.get("children").map(count).unwrap_or(0)
                }
            }
            _ => 0,
        }
    }
    serde_json::from_str(children)
        .map(|value| count(&value))
        .unwrap_or(0)
}

/// Fills in each verse's `note_start`, for verses given in reading order.
///
/// Where a verse doesn't directly follow the previous one (a new window, a
/// new chapter, or a gap between reference ranges), the footnotes earlier in
/// its chapter are counted from the module, so letters never depend on which
/// part of the chapter happens to be loaded.
pub(crate) fn assign_note_starts<'a>(
    conn: &Connection,
    verses: impl IntoIterator<Item = &'a mut VerseRow>,
) -> Result<()> {
    let mut previous: Option<(i64, i64, i64)> = None;
    let mut count = 0;
    for verse in verses {
        let follows = previous.is_some_and(|(book, chapter, id)| {
            book == verse.book_id && chapter == verse.chapter && id + 1 == verse.id
        });
        if !follows {
            count = notes_before(conn, verse)?;
        }
        verse.note_start = count;
        count += count_notes(&verse.children);
        previous = Some((verse.book_id, verse.chapter, verse.id));
    }
    Ok(())
}

/// The number of footnotes in the verses before `verse` in its chapter.
fn notes_before(conn: &Connection, verse: &VerseRow) -> Result<u32> {
    let mut statement = conn.prepare_cached(
        "SELECT children FROM verses WHERE bookId = ?1 AND chapter = ?2 AND id < ?3",
    )?;
    let mut total = 0;
    for children in statement.query_map(params![verse.book_id, verse.chapter, verse.id], |row| {
        row.get::<_, String>(0)
    })? {
        total += count_notes(&children?);
    }
    Ok(total)
}

/// Whether any verse has a footnote, for listing the module's Notes tab.
pub fn has_notes(conn: &Connection) -> Result<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM verses WHERE instr(children, '\"style\":\"f\"') > 0)",
        [],
        |row| row.get(0),
    )?)
}

/// The verses with footnotes in the chapter that holds verse `sid`, in
/// reading order, each with its `note_start` so the page letters the notes
/// exactly as the reading text does. This is what the Notes tab lists.
pub fn chapter_notes(conn: &Connection, sid: &str) -> Result<Vec<VerseRow>> {
    let (book_id, chapter): (i64, i64) = conn
        .query_row(
            "SELECT bookId, chapter FROM verses WHERE sid = ?1",
            [sid],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?
        .ok_or_else(|| ModuleError::NotFound(format!("verse {sid}")))?;
    let mut statement = conn.prepare(&format!(
        "SELECT {VERSE_COLUMNS} FROM verses WHERE bookId = ?1 AND chapter = ?2 ORDER BY id"
    ))?;
    let mut verses = statement
        .query_map(params![book_id, chapter], verse_from_row)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    assign_note_starts(conn, verses.iter_mut())?;
    // `retain` keeps only the verses for which the closure returns true.
    verses.retain(|verse| count_notes(&verse.children) > 0);
    Ok(verses)
}
