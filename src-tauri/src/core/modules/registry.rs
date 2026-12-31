//! The modules open in the app, by id. Only Rust code opens a module here,
//! and every one passes the checks in `db.rs`; the page reaches them only by
//! id, through the commands (`crate::commands`).

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use crate::core::error::{ModuleError, Result};
use crate::core::modules::db::ModuleDb;
use crate::core::search::index;

/// The modules currently open, by id (such as "eng_kjv").
///
/// The app shares one registry across all its commands (Tauri's
/// `app.manage(...)`), and commands may run on several threads at once, so the map sits behind a
/// `Mutex`. Each module also has its own `Mutex`, because a SQLite
/// connection must only be used by one thread at a time. `Arc` is a shared,
/// reference-counted pointer: it lets a query keep using a module even while
/// the map itself is unlocked.
#[derive(Default)]
pub struct ModuleRegistry {
    modules: Mutex<HashMap<String, Arc<Mutex<ModuleDb>>>>,
}

impl ModuleRegistry {
    /// Opens and checks a module, then makes it available under `id`.
    /// Only Rust code calls this; the page has no command that opens files.
    pub fn open(&self, id: &str, path: &Path) -> Result<()> {
        let db = ModuleDb::open(path)?;
        let mut modules = self.lock_map()?;
        modules.insert(id.to_string(), Arc::new(Mutex::new(db)));
        Ok(())
    }

    /// Closes every module, before reopening them from a new folder.
    pub fn clear(&self) -> Result<()> {
        self.lock_map()?.clear();
        Ok(())
    }

    fn lock_map(&self) -> Result<std::sync::MutexGuard<'_, HashMap<String, Arc<Mutex<ModuleDb>>>>> {
        self.modules.lock().map_err(|_| {
            ModuleError::Task("the module registry is unusable after an earlier failure".into())
        })
    }

    /// The search index files the open modules use, with their modules'
    /// file hashes: the ones to keep when cleaning up (`core/search/index.rs`).
    pub fn search_index_files(&self) -> Result<Vec<(String, String)>> {
        let modules: Vec<_> = self.lock_map()?.values().cloned().collect();
        let mut files = Vec::new();
        for module in modules {
            let db = module.lock().map_err(|_| {
                ModuleError::Task("a module is unusable after an earlier failure".into())
            })?;
            if index::supported(&db)? {
                files.push((index::file_name(&db)?, db.file_sha256().to_string()));
            }
        }
        Ok(files)
    }

    /// The open module with this id, for the commands that query it.
    pub fn get(&self, id: &str) -> Result<Arc<Mutex<ModuleDb>>> {
        self.lock_map()?
            .get(id)
            .cloned()
            .ok_or_else(|| ModuleError::UnknownModule(id.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::test_support::fixture_path;

    #[test]
    fn registry_serves_opened_modules_only() {
        let registry = ModuleRegistry::default();
        assert!(matches!(
            registry.get("eng_kjv"),
            Err(ModuleError::UnknownModule(_))
        ));
        registry.open("eng_kjv", &fixture_path()).unwrap();
        assert!(registry.get("eng_kjv").is_ok());
    }
}
