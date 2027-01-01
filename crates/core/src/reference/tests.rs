use super::books::{BOOKS, ORDINALS};
use super::versification::KJV_BOOKS;
use super::*;
use crate::bible::RefRange;

fn point(input: &str) -> String {
    match parse_search(input) {
        Search::Point { sid } => sid,
        other => panic!("{input:?} should be a place, got {other:?}"),
    }
}

/// The ranges as "FROM-TO" or "FROM", for short expectations.
fn passages(input: &str) -> Vec<String> {
    match parse_search(input) {
        Search::Passages { ranges, .. } => ranges.iter().map(range_text).collect(),
        other => panic!("{input:?} should be passages, got {other:?}"),
    }
}

fn range_text(range: &RefRange) -> String {
    match &range.to {
        Some(to) => format!("{}-{to}", range.from),
        None => range.from.clone(),
    }
}

fn is_words(input: &str) -> bool {
    matches!(parse_search(input), Search::Words { .. })
}

fn missing(input: &str) -> Beyond {
    match parse_search(input) {
        Search::Missing { beyond } => beyond,
        other => panic!("{input:?} should be missing, got {other:?}"),
    }
}

#[test]
fn a_verse_chapter_or_book_is_a_place() {
    assert_eq!(point("John 3:16"), "JHN 3:16");
    assert_eq!(point("gen 1"), "GEN 1:1");
    assert_eq!(point("ps 119"), "PSA 119:1");
    assert_eq!(point("Romans"), "ROM 1:1");
    assert_eq!(point("Job 42"), "JOB 42:1");
}

#[test]
fn verses_are_written_many_ways() {
    for input in [
        "John 3:16",
        "john 3.16",
        "John 3 16",
        "John3:16",
        "JOHN 3:16",
        "jOhN 3:16",
        "  john   3 : 16 ",
        "John chapter 3 verse 16",
        "John 3 v 16",
        "John ch 3 vv 16",
        "(John 3:16)",
        "John 3:16.",
        "cf John 3:16",
        "see John 3:16",
        "John 3:16a",
        "Jn. 3:16",
    ] {
        assert_eq!(point(input), "JHN 3:16", "{input:?}");
    }
}

#[test]
fn numbered_books_are_written_many_ways() {
    for input in [
        "1 John 2",
        "1john 2",
        "I John 2",
        "First John 2",
        "1st John 2",
        "1 Jn. 2",
    ] {
        assert_eq!(point(input), "1JN 2:1", "{input:?}");
    }
    assert_eq!(point("iii john"), "3JN 1:1");
    assert_eq!(point("2nd Cor 5"), "2CO 5:1");
    // The number goes with the name: "John" alone is the Gospel.
    assert_eq!(point("John 2"), "JHN 2:1");
}

#[test]
fn book_names_of_several_words() {
    assert_eq!(point("Song of Solomon 2"), "SNG 2:1");
    assert_eq!(point("song of songs 2"), "SNG 2:1");
    assert_eq!(point("Song 2"), "SNG 2:1");
}

#[test]
fn the_kjvs_own_short_names_are_books() {
    // The app shows these in verse labels ("Jol 2:28"), so readers type them.
    for book in BOOKS {
        let short = match book.code {
            "JOL" => "Jol",
            "NAM" => "Nam",
            _ => continue,
        };
        assert_eq!(point(&format!("{short} 1:2")), format!("{} 1:2", book.code));
    }
}

#[test]
fn ranges_and_lists() {
    assert_eq!(passages("John 3:16-18"), ["JHN 3:16-JHN 3:18"]);
    assert_eq!(passages("John 3:16\u{2013}18"), ["JHN 3:16-JHN 3:18"]);
    assert_eq!(passages("John 3:16 - 18"), ["JHN 3:16-JHN 3:18"]);
    assert_eq!(passages("John 3:16-4:2"), ["JHN 3:16-JHN 4:2"]);
    assert_eq!(passages("John 3:16-John 3:18"), ["JHN 3:16-JHN 3:18"]);
    assert_eq!(passages("Gen 1:1-Exo 2:3"), ["GEN 1:1-EXO 2:3"]);
    assert_eq!(passages("gen 1-3"), ["GEN 1:1-GEN 3:24"]);
    assert_eq!(passages("Gen 1-2:3"), ["GEN 1:1-GEN 2:3"]);
    assert_eq!(passages("John 3:16, 18"), ["JHN 3:16", "JHN 3:18"]);
    assert_eq!(passages("John 3:16 and 18"), ["JHN 3:16", "JHN 3:18"]);
    assert_eq!(passages("Gen 1:1-3,5"), ["GEN 1:1-GEN 1:3", "GEN 1:5"]);
    assert_eq!(passages("Rom 5:8; 8:28"), ["ROM 5:8", "ROM 8:28"]);
    assert_eq!(
        passages("Gen 1; 3"),
        ["GEN 1:1-GEN 1:31", "GEN 3:1-GEN 3:24"]
    );
    assert_eq!(
        passages("John 3:16, Romans 8"),
        ["JHN 3:16", "ROM 8:1-ROM 8:39"]
    );
    assert_eq!(passages("John 3:16 cf Rom 8:28"), ["JHN 3:16", "ROM 8:28"]);
}

#[test]
fn after_a_semicolon_a_number_is_a_chapter() {
    // Approved 2027-01-01: the old parser read this as Rom 5:8 twice.
    assert_eq!(passages("Rom 5:8; 8"), ["ROM 5:8", "ROM 8:1-ROM 8:39"]);
    // After a comma it's another verse.
    assert_eq!(passages("Rom 5:8, 9"), ["ROM 5:8", "ROM 5:9"]);
}

#[test]
fn a_place_the_book_lacks_is_said_plainly() {
    // Approved 2027-01-01: the old parser made these word searches.
    let verse = missing("John 3:40");
    assert_eq!(
        (verse.book.as_str(), verse.chapter, verse.verse, verse.count),
        ("JHN", 3, Some(40), 36)
    );
    let chapter = missing("John 22");
    assert_eq!(
        (
            chapter.book.as_str(),
            chapter.chapter,
            chapter.verse,
            chapter.count
        ),
        ("JHN", 22, None, 21)
    );
    assert_eq!(missing("Gen 50:27").count, 26);
    assert_eq!(missing("Ps 151").count, 150);
    assert_eq!(missing("Gen 0").count, 50);
    assert_eq!(missing("John 3:0").count, 36);
    assert_eq!(missing("Jude 2:1").count, 1);
    assert_eq!(missing("John 3:16, 3:40").verse, Some(40));
    assert_eq!(missing("John 99999999999").chapter, u32::MAX);
}

#[test]
fn a_range_past_the_end_is_cut_there_and_said() {
    // Approved 2027-01-01: the old parser cut it without saying so.
    let Search::Passages { ranges, shortened } = parse_search("John 3:36-40") else {
        panic!("passages");
    };
    assert_eq!(
        ranges,
        [RefRange {
            from: "JHN 3:36".into(),
            to: None
        }]
    );
    assert_eq!(
        (shortened[0].chapter, shortened[0].verse, shortened[0].count),
        (3, Some(40), 36)
    );
    let Search::Passages { ranges, shortened } = parse_search("Jude 20-30") else {
        panic!("passages");
    };
    assert_eq!(range_text(&ranges[0]), "JUD 1:20-JUD 1:25");
    assert_eq!(shortened.len(), 1);
    let Search::Passages { ranges, shortened } = parse_search("Rev 20-25") else {
        panic!("passages");
    };
    assert_eq!(range_text(&ranges[0]), "REV 20:1-REV 22:21");
    assert_eq!((shortened[0].chapter, shortened[0].verse), (25, None));
}

#[test]
fn f_is_the_next_verse_and_ff_to_the_chapters_end() {
    // Approved 2027-01-01: the old parser read "f" as "ff".
    assert_eq!(passages("John 3:16f"), ["JHN 3:16-JHN 3:17"]);
    assert_eq!(passages("John 3:16 f"), ["JHN 3:16-JHN 3:17"]);
    assert_eq!(passages("John 3:16ff"), ["JHN 3:16-JHN 3:36"]);
    // The last verse has none after it.
    assert_eq!(point("John 3:36f"), "JHN 3:36");
}

#[test]
fn a_range_typed_backwards_is_read_in_order() {
    // Approved 2027-01-01.
    assert_eq!(passages("John 3:18-16"), ["JHN 3:16-JHN 3:18"]);
    assert_eq!(passages("Gen 2-1"), ["GEN 1:1-GEN 2:25"]);
    // All of Psalm 119, so the place Psalm 119.
    assert_eq!(point("Ps 119:176-1"), "PSA 119:1");
    assert_eq!(passages("Rom 8:28-Rom 8:1"), ["ROM 8:1-ROM 8:28"]);
}

#[test]
fn a_shorter_end_number_takes_the_starts_first_digits() {
    // Decided 2027-01-01, as the old parser read them.
    assert_eq!(passages("2 Thess 2:11-7"), ["2TH 2:11-2TH 2:17"]);
    assert_eq!(passages("John 3:16-8"), ["JHN 3:16-JHN 3:18"]);
    assert_eq!(passages("Gen 22:3-7:24"), ["GEN 22:3-GEN 27:24"]);
    assert_eq!(passages("Ps 119-20"), ["PSA 119:1-PSA 120:7"]);
    assert_eq!(passages("Jude 20-5"), ["JUD 1:20-JUD 1:25"]);
    // Only if that makes a later number: otherwise the range is backwards.
    assert_eq!(passages("John 3:18-16"), ["JHN 3:16-JHN 3:18"]);
    assert_eq!(passages("Isa 23:12-2"), ["ISA 23:2-ISA 23:12"]);
}

#[test]
fn backwards_across_books_is_the_two_places() {
    // Decided 2027-01-01: not most of the Bible between them.
    assert_eq!(passages("Phm 1:17 - Jon 2:1"), ["PHM 1:17", "JON 2:1"]);
    assert_eq!(
        passages("Rev 2 - Gen 1"),
        ["REV 2:1-REV 2:29", "GEN 1:1-GEN 1:31"]
    );
    // Forwards across books is a range.
    assert_eq!(passages("Gen 50:26-Exo 1:2"), ["GEN 50:26-EXO 1:2"]);
}

#[test]
fn books_of_one_chapter() {
    // A number alone is a verse, except 1 on its own, which is the book.
    assert_eq!(point("Jude 3"), "JUD 1:3");
    assert_eq!(point("Phm 6"), "PHM 1:6");
    assert_eq!(point("Jude 1:3"), "JUD 1:3");
    assert_eq!(point("Philem 1"), "PHM 1:1");
    assert_eq!(passages("Jude 1-3"), ["JUD 1:1-JUD 1:3"]);
    assert_eq!(passages("Jude 3, 5"), ["JUD 1:3", "JUD 1:5"]);
    assert_eq!(passages("Obad 3-5"), ["OBA 1:3-OBA 1:5"]);
}

#[test]
fn anything_else_is_a_word_search() {
    for input in [
        "grace",
        "faith hope",
        "job patience",
        "rom 8:28 love",
        "\"job\"",
        "\u{201C}mark\u{201D}",
        "3:16",
        "John 3:16 18",
        "lemma:logos",
        "exact:logos",
        "G3056",
        "",
        "   ",
        "Canticles 2",
        "Tobit 1",
        "Sirach 1",
        "1 Macc 1",
        "Gen 1ff",
    ] {
        assert!(is_words(input), "{input:?} should be words");
    }
    // Words come back as typed, and quoted ones trimmed.
    assert_eq!(
        parse_search(" \"job\" "),
        Search::Words {
            text: "\"job\"".into()
        }
    );
    assert_eq!(
        parse_search("faith  hope"),
        Search::Words {
            text: "faith  hope".into()
        }
    );
}

#[test]
fn a_dash_while_typing_leaves_the_place() {
    assert_eq!(point("John 3:16-"), "JHN 3:16");
    assert_eq!(point("John 3:"), "JHN 3:1");
    assert_eq!(point("gen 1:1;"), "GEN 1:1");
}

#[test]
fn every_name_belongs_to_one_book() {
    let mut seen = std::collections::HashMap::new();
    for book in BOOKS {
        for name in book.names {
            if let Some(other) = seen.insert((book.ordinal, *name), book.code) {
                panic!("{name:?} is both {other} and {}", book.code);
            }
            // Names are lower case, one space between words.
            assert_eq!(*name, name.to_lowercase());
            assert_eq!(*name, name.split_whitespace().collect::<Vec<_>>().join(" "));
        }
    }
    assert_eq!(ORDINALS.len(), 3);
}

#[test]
fn every_book_is_reached_by_its_names_and_its_code() {
    for (index, book) in BOOKS.iter().enumerate() {
        assert_eq!(
            book.code, KJV_BOOKS[index].0,
            "same order as the verse counts"
        );
        let prefixes: Vec<String> = match book.ordinal {
            0 => vec![String::new()],
            n => ORDINALS[n as usize - 1]
                .1
                .iter()
                .map(|p| format!("{p} "))
                .collect(),
        };
        for prefix in &prefixes {
            for name in book.names {
                assert_eq!(
                    point(&format!("{prefix}{name} 1:1")),
                    format!("{} 1:1", book.code),
                    "{prefix}{name}"
                );
            }
        }
    }
}

#[test]
fn the_verse_counts_are_the_kjvs() {
    assert_eq!(KJV_BOOKS.len(), 66);
    let chapters: usize = KJV_BOOKS.iter().map(|(_, counts)| counts.len()).sum();
    let verses: usize = KJV_BOOKS
        .iter()
        .flat_map(|(_, counts)| counts.iter())
        .map(|&n| n as usize)
        .sum();
    assert_eq!((chapters, verses), (1189, 31102));
}

#[test]
fn the_verse_counts_match_the_signed_kjv() {
    let kjv = crate::test_support::kjv();
    let outline = crate::bible::book_outline(kjv.conn()).unwrap();
    assert_eq!(outline.len(), KJV_BOOKS.len());
    for (book, (code, counts)) in outline.iter().zip(KJV_BOOKS) {
        assert_eq!(book.code, *code);
        let counts: Vec<u32> = counts.iter().map(|&n| u32::from(n)).collect();
        assert_eq!(book.verses, counts, "{code}");
    }
}

// ---- Comparing with recorded answers ----

/// Every verse's place in canonical order, by sid.
fn verse_numbers() -> std::collections::HashMap<String, usize> {
    let mut numbers = std::collections::HashMap::new();
    for (code, counts) in KJV_BOOKS {
        for (chapter, &verses) in counts.iter().enumerate() {
            for verse in 1..=verses {
                let n = numbers.len();
                numbers.insert(format!("{code} {}:{verse}", chapter + 1), n);
            }
        }
    }
    numbers
}

/// The verses ranges show, each once, in the order the app lists them.
fn expand(ranges: &[RefRange], numbers: &std::collections::HashMap<String, usize>) -> Vec<usize> {
    let mut seen = std::collections::HashSet::new();
    let mut verses = Vec::new();
    for range in ranges {
        let from = numbers[&range.from];
        let to = range.to.as_ref().map_or(from, |to| numbers[to]);
        for n in from.min(to)..=from.max(to) {
            if seen.insert(n) {
                verses.push(n);
            }
        }
    }
    verses
}

/// What a search shows, in a form two parsers can be compared by.
#[derive(Debug, PartialEq)]
enum Shown {
    Place(String),
    Verses(Vec<usize>),
    Missing,
    Words,
}

fn shown(search: &Search, numbers: &std::collections::HashMap<String, usize>) -> Shown {
    match search {
        Search::Point { sid } => Shown::Place(sid.clone()),
        Search::Passages { ranges, .. } => Shown::Verses(expand(ranges, numbers)),
        Search::Missing { .. } => Shown::Missing,
        Search::Words { .. } => Shown::Words,
    }
}

/// One answer written as in `test-vectors/references/README.md`.
fn answer(text: &str, numbers: &std::collections::HashMap<String, usize>) -> Shown {
    let (kind, rest) = text.split_once(' ').unwrap_or((text, ""));
    match kind {
        "place" => Shown::Place(rest.to_string()),
        "verses" => {
            let ranges: Vec<RefRange> = rest
                .split("; ")
                .map(|range| {
                    let (from, to) = match range.split_once('-') {
                        Some((from, to)) => (from, Some(to.to_string())),
                        None => (range, None),
                    };
                    RefRange {
                        from: from.to_string(),
                        to,
                    }
                })
                .collect();
            Shown::Verses(expand(&ranges, numbers))
        }
        "missing" => Shown::Missing,
        "words" => Shown::Words,
        other => panic!("unknown answer {other:?}"),
    }
}

#[test]
fn the_recorded_references_give_the_same_verses() {
    let numbers = verse_numbers();
    let text = include_str!("../../test-vectors/references/references.tsv");
    let mut checked = 0;
    let mut wrong = Vec::new();
    for line in text.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let (input, expected) = (fields[0], fields[1]);
        // A line that differs from the old parser gives both, and why.
        assert!(fields.len() == 2 || fields.len() == 4, "{line:?}");
        if shown(&parse_search(input), &numbers) != answer(expected, &numbers) {
            wrong.push(format!(
                "{input:?}: expected {expected}, got {:?}",
                parse_search(input)
            ));
        }
        checked += 1;
    }
    assert_eq!(checked, 9010);
    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        wrong[..wrong.len().min(20)].join("\n")
    );
}
