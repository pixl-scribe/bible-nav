//! The core: everything Bible Nav knows about modules (Bibles and
//! lexicons), as plain Rust that knows nothing of Tauri or the page: the
//! `bible-nav-core` library crate. The app's Tauri commands
//! (`src-tauri/src/commands/`) are one interface to it; the planned MCP
//! server for AI assistants will be another (`docs/architecture.md`,
//! "Layers and interfaces").
//!
//! - `integrity`: everything that protects the text: signed manifests, keys,
//!   key statements, trust, pins, and the text and content roots.
//! - `modules`: opening module files, the visible modules folder, and the
//!   modules open now.
//! - `bible`: the queries the app runs against a Bible.
//! - `lexicon`: queries on lexicon modules.
//! - `reference`: reading references as typed ("John 3:16").
//! - `search`: word search, and the search indexes for Greek Bibles.
//! - `catalog`: the list of modules to download, and downloading them.
//! - `error`, `problem`: errors, and problems for the reader as message keys.

pub mod bible;
pub mod catalog;
pub mod error;
pub mod integrity;
pub mod lexicon;
pub mod modules;
pub mod problem;
pub mod reference;
pub mod search;

// Helpers for tests: this crate's own, and the app's (the `test-support`
// feature, which only the app's dev-dependency turns on).
#[cfg(any(test, feature = "test-support"))]
pub mod test_support;
