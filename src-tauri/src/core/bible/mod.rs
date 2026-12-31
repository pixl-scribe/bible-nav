//! The queries the app runs against a Bible.
//!
//! Every value from the page is passed as a bound parameter (`?1`, `?2`, ...),
//! never pasted into the SQL text, so nothing the page sends can change what
//! a query does.
//!
//! Verse text (`children`) is returned as the JSON string stored in the
//! module. The page parses it, so this code doesn't need to know its shape.
//!
//! - `rows`: the verse and heading rows every query returns.
//! - `info`: the Bible's details, its books and its chapters' verse counts.
//! - `chapters`: whole chapters for infinite scrolling, and nearby verses.
//! - `references`: verses by reference, in the order they were typed.
//! - `notes`: counting footnotes, and the verses the Notes tab lists.
//!
//! Everything is re-exported here, so callers write `bible::chapter_at`.

mod chapters;
mod info;
mod notes;
mod references;
mod rows;

pub use chapters::*;
pub use info::*;
pub use notes::*;
pub use references::*;
pub use rows::*;

#[cfg(test)]
mod tests;
