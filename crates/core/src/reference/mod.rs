//! Reading references as a reader types them ("John 3:16", "Rom 5:8; 8:28",
//! "1 Cor 13", "Ps 23"), for every interface: the app's search box and the
//! planned MCP server. Written for Bible Nav, with no outside library.
//!
//! - `parse`: `parse_search`, which tells references from words, and checks
//!   every place against the KJV's chapter and verse counts.
//! - `books`: the names and abbreviations a reader may type for each book.
//! - `versification`: how many verses each chapter has, in the KJV's
//!   numbering, which every typed reference uses.

mod books;
mod parse;
mod versification;

pub use parse::{parse_search, Beyond, Search};

#[cfg(test)]
mod tests;
