//! Word search.
//!
//! - `full_text`: word search over a module's own full-text index (English).
//! - `index`: the search indexes the app builds for Greek Bibles.
//! - `word_search`: searches through those indexes (every form, exact,
//!   lemma, Strong's number).

pub mod full_text;
pub mod index;
pub mod word_search;
