//! Everything that protects the text: a module opens only if these checks
//! pass (`docs/architecture.md`, "Check before opening"). Review every change
//! here with care: a mistake weakens preservation without any visible sign.
//!
//! - `manifest`: checks a module's signed manifest before it's opened.
//! - `keys`: the public keys and key statements built into the app.
//! - `statements`: key statements, which revoke and add primary keys.
//! - `trust`: which keys sign modules now, from the keys and statements.
//! - `pins`: pinned editions, whose text the app knows by its root.
//! - `text_tree`: computes a Bible's text and content roots.
//! - `lexicon_tree`: computes a lexicon's keys and content roots.

pub mod keys;
pub mod lexicon_tree;
pub mod manifest;
pub mod pins;
pub mod statements;
pub mod text_tree;
pub mod trust;
