/**
 * What a search is, as Rust's reference parser reads it. Matches `Search`
 * in crates/core/src/reference/parse.rs.
 */
export type SearchRequest =
  /** One place to read from: a verse, or a chapter's or book's start. */
  | { kind: 'point'; sid: string }
  /**
   * Verses to show one by one, in the order typed; `shortened` lists the
   * ranges cut at the end of their chapter or book.
   */
  | { kind: 'passages'; ranges: RefRange[]; shortened: Beyond[] }
  /** A chapter or verse the book doesn't have ("John 3:40"). */
  | { kind: 'missing'; beyond: Beyond }
  /** Words to search for, as typed. */
  | { kind: 'words'; text: string };

/** A verse or range of verses by sid. Matches `RefRange` in crates/core/src/bible/references.rs. */
export interface RefRange {
  from: string;
  to?: string;
}

/**
 * A place past the end of its book (no `verse`: the book has `count`
 * chapters) or of its chapter (the chapter has `count` verses). Matches
 * `Beyond` in crates/core/src/reference/parse.rs.
 */
export interface Beyond {
  /** The book's USX code, such as 'JHN'. */
  book: string;
  chapter: number;
  verse?: number;
  count: number;
}
