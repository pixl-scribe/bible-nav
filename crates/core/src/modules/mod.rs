//! Module files: opening and checking them, the visible modules folder they
//! live in, and the ones the app has open.
//!
//! - `db`: the only code that opens a module file, after its checks.
//! - `store`: the visible modules folder on disk.
//! - `registry`: the modules open now, by id.

pub mod db;
pub mod registry;
pub mod store;
