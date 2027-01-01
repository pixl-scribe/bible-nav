//! The Tauri commands: the only way the web page can reach Rust. This is the
//! app's adapter in `docs/architecture.md`: thin functions that take what
//! the page sends, ask the core (`crate::core`), and return its answer. They
//! hold no logic of their own.
//!
//! The page calls these with `invoke`, for example:
//! `invoke('books', { moduleId: 'eng_kjv' })`. Tauri converts the argument
//! names from camelCase, and turns the return value into JSON.
//!
//! The page can only ask for modules by id. It can't open files or choose
//! paths: Rust code decides which files are opened, through
//! `ModuleRegistry::open`, and every one passes the checks in `db.rs`.
//!
//! - `bible`: books, chapters, references and notes.
//! - `lexicon`: lexicon entries.
//! - `search`: reading what was typed, word searches and suggestions.
//! - `folder`: the modules folder, and loading it at startup.
//! - `downloads`: the Modules dialog's catalog, downloads and deletions.

pub mod bible;
pub mod downloads;
pub mod folder;
pub mod lexicon;
pub mod search;

use rusqlite::Connection;
use tauri::{AppHandle, Manager, Runtime};

use bible_nav_core::error::{ModuleError, Result};
use bible_nav_core::integrity::manifest::ModuleKind;
use bible_nav_core::modules::registry::ModuleRegistry;
use bible_nav_core::search::index::{self, SearchIndexes};

/// Runs a query on a background thread, so a slow query never freezes the
/// window. `query` is a closure: a function value, like an arrow function in
/// TypeScript. `move` makes it take ownership of what it uses, which Rust
/// requires before handing it to another thread.
///
/// `run` is for Bible queries: a lexicon has none of a Bible's tables, so
/// asking one for verses is refused plainly instead of failing in SQL.
pub(crate) async fn run<T, F>(registry: &ModuleRegistry, module_id: &str, query: F) -> Result<T>
where
    T: Send + 'static,
    F: FnOnce(&Connection) -> Result<T> + Send + 'static,
{
    run_kind(registry, module_id, Some(ModuleKind::Bible), query).await
}

/// Runs a query on a Bible, with its search index (`core/search/index.rs`) if it
/// has one: Greek Bibles do, built on first use; others get `None`.
pub(crate) async fn run_indexed<R, T, F>(
    app: AppHandle<R>,
    registry: &ModuleRegistry,
    module_id: &str,
    query: F,
) -> Result<T>
where
    R: Runtime,
    T: Send + 'static,
    F: FnOnce(&Connection, Option<&Connection>) -> Result<T> + Send + 'static,
{
    let module = registry.get(module_id)?;
    tauri::async_runtime::spawn_blocking(move || {
        let db = module.lock().map_err(|_| {
            ModuleError::Task("the module is unusable after an earlier failure".into())
        })?;
        if db.kind() != ModuleKind::Bible {
            return Err(ModuleError::Unsupported("not a Bible".into()));
        }
        if !index::supported(&db)? {
            return query(db.conn(), None);
        }
        let index = app.state::<SearchIndexes>().get(&db)?;
        let index = index.lock().map_err(|_| {
            ModuleError::Task("a search index is unusable after an earlier failure".into())
        })?;
        query(db.conn(), Some(&index))
    })
    .await
    .map_err(|error| ModuleError::Task(error.to_string()))?
}

/// Runs a query on a module of the kind `kind`, or of any kind if `None`.
pub(crate) async fn run_kind<T, F>(
    registry: &ModuleRegistry,
    module_id: &str,
    kind: Option<ModuleKind>,
    query: F,
) -> Result<T>
where
    T: Send + 'static,
    F: FnOnce(&Connection) -> Result<T> + Send + 'static,
{
    let module = registry.get(module_id)?;
    let module_id = module_id.to_string();
    tauri::async_runtime::spawn_blocking(move || {
        let db = module.lock().map_err(|_| {
            ModuleError::Task("the module is unusable after an earlier failure".into())
        })?;
        if let Some(kind) = kind {
            if db.kind() != kind {
                return Err(ModuleError::Unsupported(format!(
                    "{module_id} is a {}, not a {}",
                    kind_name(db.kind()),
                    kind_name(kind)
                )));
            }
        }
        query(db.conn())
    })
    .await
    .map_err(|error| ModuleError::Task(error.to_string()))?
}

fn kind_name(kind: ModuleKind) -> &'static str {
    match kind {
        ModuleKind::Bible => "Bible",
        ModuleKind::Lexicon => "lexicon",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bible_nav_core::bible;
    use bible_nav_core::test_support::fixture_path;

    #[test]
    fn queries_run_through_the_registry() {
        let registry = ModuleRegistry::default();
        registry.open("eng_kjv", &fixture_path()).unwrap();
        let books =
            tauri::async_runtime::block_on(run(&registry, "eng_kjv", bible::books)).unwrap();
        assert_eq!(books.len(), 66);
        let unknown = tauri::async_runtime::block_on(run(&registry, "grc_tr", bible::books));
        assert!(matches!(unknown, Err(ModuleError::UnknownModule(_))));
    }
}
