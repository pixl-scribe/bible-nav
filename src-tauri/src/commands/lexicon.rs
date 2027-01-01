//! Commands that read a lexicon (Strong's, Liddell and Scott, BDB).

use tauri::State;

use super::run_kind;
use bible_nav_core::error::{ModuleError, Result};
use bible_nav_core::integrity::manifest::ModuleKind;
use bible_nav_core::lexicon::{self, LexiconEntry};
use bible_nav_core::modules::registry::ModuleRegistry;

/// The entries of a lexicon that a Strong's number or lemma leads to.
/// `kind` is "strong" or "lemma". A Strong's number may be written as the
/// Bible writes it ("H0430"); it's put in normal form first.
#[tauri::command]
pub async fn lexicon_lookup(
    registry: State<'_, ModuleRegistry>,
    module_id: String,
    kind: String,
    value: String,
) -> Result<Vec<LexiconEntry>> {
    let value = match kind.as_str() {
        "strong" => match lexicon::normalize_strong(&value) {
            Some(normal) => normal,
            None => return Ok(Vec::new()),
        },
        "lemma" => value,
        _ => {
            return Err(ModuleError::Unsupported(format!(
                "{kind} isn't a kind of lookup"
            )))
        }
    };
    run_kind(
        &registry,
        &module_id,
        Some(ModuleKind::Lexicon),
        move |conn| lexicon::lookup(conn, &kind, &value),
    )
    .await
}

/// One lexicon entry by its key, such as "H7218", for a link inside an
/// entry or the Back button.
#[tauri::command]
pub async fn lexicon_entry(
    registry: State<'_, ModuleRegistry>,
    module_id: String,
    key: String,
) -> Result<Option<LexiconEntry>> {
    run_kind(
        &registry,
        &module_id,
        Some(ModuleKind::Lexicon),
        move |conn| lexicon::entry_by_key(conn, &key),
    )
    .await
}
