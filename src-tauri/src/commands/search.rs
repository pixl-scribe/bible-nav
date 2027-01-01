//! Commands for searches: reading what was typed (`parse_search`), and word
//! searches and suggestions, through a Greek Bible's own search index where
//! it has one (`word_search`), else the module's full-text index
//! (`full_text`).

use tauri::{AppHandle, Runtime, State};

use super::{run, run_indexed};
use bible_nav_core::bible::{IndexedVerse, VerseRow};
use bible_nav_core::error::Result;
use bible_nav_core::modules::registry::ModuleRegistry;
use bible_nav_core::search::full_text::{self, WordSuggestion};
use bible_nav_core::search::word_search;

/// Every verse matching a word search, in Bible order (see `search`).
#[tauri::command]
pub async fn text_sids<R: Runtime>(
    app: AppHandle<R>,
    registry: State<'_, ModuleRegistry>,
    module_id: String,
    search: String,
) -> Result<Vec<String>> {
    run_indexed(app, &registry, &module_id, move |conn, index| match index {
        Some(index) => word_search::sids(conn, index, &search),
        None => full_text::text_sids(conn, &search),
    })
    .await
}

/// One page of a word search's verses, with the words that matched.
#[tauri::command]
pub async fn text_verses<R: Runtime>(
    app: AppHandle<R>,
    registry: State<'_, ModuleRegistry>,
    module_id: String,
    search: String,
    offset: u32,
    limit: u32,
) -> Result<Vec<IndexedVerse>> {
    run_indexed(app, &registry, &module_id, move |conn, index| match index {
        Some(index) => word_search::verses(conn, index, &search, offset, limit),
        None => full_text::text_verses(conn, &search, offset, limit),
    })
    .await
}

/// Lemmas of a Greek Bible beginning with what's typed (Greek, accents
/// aside, or Latin letters), the most used first, each with how many verses
/// have it. Empty for a Bible without a search index.
#[tauri::command]
pub async fn lemma_suggestions<R: Runtime>(
    app: AppHandle<R>,
    registry: State<'_, ModuleRegistry>,
    module_id: String,
    prefix: String,
    limit: u32,
) -> Result<Vec<word_search::LemmaSuggestion>> {
    run_indexed(app, &registry, &module_id, move |_, index| match index {
        Some(index) => word_search::lemma_suggestions(index, &prefix, limit),
        None => Ok(Vec::new()),
    })
    .await
}

/// What each term of a search looks for in a Greek Bible ("every form of
/// λόγος"), for the summary above the results. Empty for a Bible without a
/// search index, whose searches are described by the page.
#[tauri::command]
pub async fn describe_search<R: Runtime>(
    app: AppHandle<R>,
    registry: State<'_, ModuleRegistry>,
    module_id: String,
    search: String,
) -> Result<Vec<word_search::TermSummary>> {
    run_indexed(app, &registry, &module_id, move |_, index| match index {
        Some(index) => word_search::describe(index, &search),
        None => Ok(Vec::new()),
    })
    .await
}

/// The verses with these sids, in order, skipping any this module lacks:
/// a parallel text showing another Bible's search results.
#[tauri::command]
pub async fn verses_for_sids(
    registry: State<'_, ModuleRegistry>,
    module_id: String,
    sids: Vec<String>,
) -> Result<Vec<VerseRow>> {
    run(&registry, &module_id, move |conn| {
        full_text::verses_for_sids(conn, &sids)
    })
    .await
}

/// Words beginning with what's typed, with how many verses have each.
#[tauri::command]
pub async fn word_suggestions(
    registry: State<'_, ModuleRegistry>,
    module_id: String,
    prefix: String,
    limit: u32,
) -> Result<Vec<WordSuggestion>> {
    run(&registry, &module_id, move |conn| {
        full_text::word_suggestions(conn, &prefix, limit)
    })
    .await
}

/// What a search is: a place, verses by reference, a reference to a place
/// the book lacks, or words (`bible_nav_core::reference`). It needs no
/// module: every typed reference uses the KJV's numbering.
#[tauri::command]
pub fn parse_search(search: String) -> bible_nav_core::reference::Search {
    bible_nav_core::reference::parse_search(&search)
}
