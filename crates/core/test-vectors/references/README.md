# Reference test cases

`references.tsv` holds 9,010 searches and what Bible Nav's reference
parser (`crates/core/src/reference/`) must make of each. The test
`the_recorded_references_give_the_same_verses` in
`crates/core/src/reference/tests.rs` checks every line.

Until 2027-01-01 the app read references with the JavaScript library
`bible-passage-reference-parser` 4.0.0 (MIT), through its own
`search-parser.ts` and `osis-to-ranges.ts`. When the Rust parser replaced
it, every case here was first given to the old parser
(`old-answers.mjs` is that code, run with Node), and its answers recorded.
Where the new parser answers differently, the line keeps the old answer
and gives the reason, each one decided by the maintainer.

## The cases

- every spelling of every book in `books.rs`, with each way of writing a
  book's number ("1", "i", "first", "1st"), in seven shapes ("Gen",
  "Gen 1", "Gen 2:3", "Gen 1:1-5", "Gen 2-3", "Gen. 1:2", "GEN 1:1");
- 6,000 references chosen at random (seed 20270101) from the KJV's books,
  chapters and verses, about one in ten past the end of its chapter or
  book, as verses, chapters, ranges and lists of every kind the parser
  reads, in upper and lower case;
- some word searches, a few of which are book names ("job", "acts").

## The format

One case per line, tab-separated:

```
input <TAB> expected [<TAB> old answer <TAB> reason]
```

An answer is one of:

- `place JHN 3:16`: a place to read from (a verse, or the start of a
  chapter or book);
- `verses JHN 3:16-JHN 3:18; ROM 8:28`: verses shown one by one, as ranges
  in the order typed;
- `missing JHN 3:40` or `missing JHN 22`: a verse or chapter the book
  doesn't have;
- `words`: a word search.

Verses are compared as the app shows them: each range's verses in order,
each verse once.

## The reasons

- **a backwards range is read in order:** "John 3:18-16" is 3:16-18 (the
  old parser showed the two verses); across books it's still the two places.
- **a place the book lacks is said plainly:** "John 3:40" (the old parser
  made it a word search, or left that part out of a list).
- **a range past the end is cut there and said:** "John 3:36-40".
- **the KJV's own short names:** "Jol" and "Nam", as the app's verse labels
  write them.
- **every ordinal for numbered books:** "I Ch" and "First Ch" are 1
  Chronicles, as "1 Ch" was.
- **each chapter listed as typed:** "Hag 1; 2" lists both chapters (the old
  parser took it as the whole book); the verses are the same.
