//! Commands that read a Bible: its books, chapters, references and notes.

use tauri::State;

use super::{run, run_kind};
use bible_nav_core::bible::{self, Book, BookOutline, IndexedVerse, ModuleInfo, RefRange, VerseRow};
use bible_nav_core::error::Result;
use bible_nav_core::modules::registry::ModuleRegistry;

#[tauri::command]
pub async fn module_info(
    registry: State<'_, ModuleRegistry>,
    module_id: String,
) -> Result<ModuleInfo> {
    run_kind(&registry, &module_id, None, bible::module_info).await
}

#[tauri::command]
pub async fn books(registry: State<'_, ModuleRegistry>, module_id: String) -> Result<Vec<Book>> {
    run(&registry, &module_id, bible::books).await
}

/// Every book's chapters and their verse counts.
#[tauri::command]
pub async fn book_outline(
    registry: State<'_, ModuleRegistry>,
    module_id: String,
) -> Result<Vec<BookOutline>> {
    run(&registry, &module_id, bible::book_outline).await
}

/// The sids of every verse in the reference ranges.
#[tauri::command]
pub async fn ref_sids(
    registry: State<'_, ModuleRegistry>,
    module_id: String,
    ranges: Vec<RefRange>,
) -> Result<Vec<String>> {
    run(&registry, &module_id, move |conn| {
        bible::ref_sids(conn, &ranges)
    })
    .await
}

/// One page of the verses in the reference ranges.
#[tauri::command]
pub async fn ref_verses(
    registry: State<'_, ModuleRegistry>,
    module_id: String,
    ranges: Vec<RefRange>,
    offset: u32,
    limit: u32,
) -> Result<Vec<IndexedVerse>> {
    run(&registry, &module_id, move |conn| {
        bible::ref_verses(conn, &ranges, offset, limit)
    })
    .await
}

/// One whole chapter for infinite scrolling: the chapter holding `sid`, or
/// `offset` chapters after (positive) or before (negative) it. `None` past
/// either end of the module.
#[tauri::command]
pub async fn chapter_at(
    registry: State<'_, ModuleRegistry>,
    module_id: String,
    sid: String,
    offset: i32,
) -> Result<Option<bible::ChapterText>> {
    run(&registry, &module_id, move |conn| {
        bible::chapter_at(conn, &sid, offset)
    })
    .await
}

/// The verse to show for `sid` in this module, when the reader switches
/// Bibles: `sid`, or the nearest verse the module has.
#[tauri::command]
pub async fn nearest_sid(
    registry: State<'_, ModuleRegistry>,
    module_id: String,
    sid: String,
) -> Result<Option<String>> {
    run(&registry, &module_id, move |conn| {
        bible::nearest_sid(conn, &sid)
    })
    .await
}

/// The verses with footnotes in the chapter holding verse `sid`.
#[tauri::command]
pub async fn chapter_notes(
    registry: State<'_, ModuleRegistry>,
    module_id: String,
    sid: String,
) -> Result<Vec<VerseRow>> {
    run(&registry, &module_id, move |conn| {
        bible::chapter_notes(conn, &sid)
    })
    .await
}
