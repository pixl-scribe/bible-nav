//! Verses by reference ("Romans 8; John 1"), in the order they were typed.

use rusqlite::{params_from_iter, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use super::notes::assign_note_starts;
use super::rows::{attach_headings, verse_from_row, VerseRow, VERSE_COLUMNS};
use crate::error::{ModuleError, Result};

/// A verse or a range of verses, given by sids such as "JHN 3:16".
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RefRange {
    pub from: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

/// A verse within a reference search, with its position in the results.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexedVerse {
    pub idx: i64,
    #[serde(flatten)]
    pub verse: VerseRow,
}

/// The id of the verse with this sid, such as "JHN 3:16".
pub fn verse_id_for_sid(conn: &Connection, sid: &str) -> Result<i64> {
    conn.query_row("SELECT id FROM verses WHERE sid = ?1", [sid], |row| {
        row.get(0)
    })
    .optional()?
    .ok_or_else(|| ModuleError::NotFound(format!("verse {sid}")))
}

/// Turns reference ranges into verse-id ranges, failing if a sid is unknown.
fn id_ranges(conn: &Connection, ranges: &[RefRange]) -> Result<Vec<(i64, i64)>> {
    ranges
        .iter()
        .map(|range| {
            let from = verse_id_for_sid(conn, &range.from)?;
            let to = match &range.to {
                Some(to) => verse_id_for_sid(conn, to)?,
                None => from,
            };
            Ok((from.min(to), from.max(to)))
        })
        .collect()
}

/// Builds the `WHERE` and `ORDER BY` parts for verses in the ranges, with
/// one pair of placeholders per range in each, and the matching parameter
/// values in the order the placeholders appear. Only placeholders go into
/// the SQL text; the values are bound separately.
///
/// The verses come in the order the reader typed the references ("Romans 8;
/// John 1" lists Romans first), and in canonical order within a range. A
/// verse in more than one range comes once, with the first range naming it.
/// So in `(id BETWEEN ? AND ?) OR (...)` the `CASE` below gives each verse
/// the number of its first range, and `id` orders within it.
fn range_filter(id_ranges: &[(i64, i64)]) -> (String, String, Vec<i64>) {
    let clause = vec!["(id BETWEEN ? AND ?)"; id_ranges.len()].join(" OR ");
    let cases: String = (0..id_ranges.len())
        .map(|position| format!(" WHEN id BETWEEN ? AND ? THEN {position}"))
        .collect();
    let order = format!("CASE{cases} END, id");
    let pairs = id_ranges.iter().flat_map(|&(from, to)| [from, to]);
    // Once for the WHERE clause, then again for the ORDER BY.
    let values = pairs.clone().chain(pairs).collect();
    (clause, order, values)
}

/// The sids of every verse in the ranges, in the order the ranges were given
/// (see `range_filter`).
pub fn ref_sids(conn: &Connection, ranges: &[RefRange]) -> Result<Vec<String>> {
    let ids = id_ranges(conn, ranges)?;
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let (clause, order, values) = range_filter(&ids);
    let mut statement = conn.prepare(&format!(
        "SELECT sid FROM verses WHERE {clause} ORDER BY {order}"
    ))?;
    let sids = statement
        .query_map(params_from_iter(values), |row| row.get(0))?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    Ok(sids)
}

/// One page of the verses in the ranges: `limit` verses starting at result
/// number `offset`. Each verse carries its result number as `idx`.
pub fn ref_verses(
    conn: &Connection,
    ranges: &[RefRange],
    offset: u32,
    limit: u32,
) -> Result<Vec<IndexedVerse>> {
    let ids = id_ranges(conn, ranges)?;
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let (clause, order, mut values) = range_filter(&ids);
    values.push(i64::from(limit));
    values.push(i64::from(offset));
    let mut statement = conn.prepare(&format!(
        "SELECT {VERSE_COLUMNS} FROM verses WHERE {clause} ORDER BY {order} LIMIT ? OFFSET ?"
    ))?;
    let mut verses = statement
        .query_map(params_from_iter(values), verse_from_row)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    assign_note_starts(conn, verses.iter_mut())?;
    attach_headings(conn, &mut verses)?;
    Ok(verses
        .into_iter()
        .zip(i64::from(offset)..)
        .map(|(verse, idx)| IndexedVerse { idx, verse })
        .collect())
}
