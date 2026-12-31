//! The core: everything Bible Nav knows about modules (Bibles and
//! lexicons), as plain Rust that knows nothing of Tauri or the page. The
//! Tauri commands (`crate::commands`) are one interface to it; the planned
//! MCP server for AI assistants will be another (`docs/architecture.md`,
//! "Layers and interfaces"), when this moves into a library crate of its own.
//!
//! - `integrity`: everything that protects the text: signed manifests, keys,
//!   key statements, trust, pins, and the text and content roots.
//! - `modules`: opening module files, the visible modules folder, and the
//!   modules open now.
//! - `bible`: the queries the app runs against a Bible.
//! - `lexicon`: queries on lexicon modules.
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
pub mod search;

#[cfg(test)]
pub mod test_support;
