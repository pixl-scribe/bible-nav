//! Tests of the Bible queries, run against the bundled KJV.

use super::*;
use crate::core::error::ModuleError;

fn verse_sids(chapter: &ChapterText) -> Vec<String> {
    chapter
        .paragraphs
        .iter()
        .flat_map(|paragraph| paragraph.verses.iter().map(|verse| verse.sid.clone()))
        .collect()
}

#[test]
fn a_chapter_comes_whole_with_its_headings() {
    let db = crate::core::test_support::kjv();
    let genesis = chapter_at(db.conn(), "GEN 1:5", 0).unwrap().unwrap();
    assert_eq!(genesis.sid, "GEN 1");
    assert_eq!(genesis.book_code, "GEN");
    let sids = verse_sids(&genesis);
    assert_eq!(sids.len(), 31);
    assert_eq!(sids.first().map(String::as_str), Some("GEN 1:1"));
    assert_eq!(sids.last().map(String::as_str), Some("GEN 1:31"));
    // Psalm 3's title is a heading paragraph before verse 1.
    let psalm = chapter_at(db.conn(), "PSA 3:1", 0).unwrap().unwrap();
    assert_eq!(
        psalm.paragraphs[0]
            .heading
            .as_ref()
            .map(|h| h.style.as_str()),
        Some("d")
    );
}

#[test]
fn neighbouring_chapters_cross_books_and_stop_at_the_ends() {
    let db = crate::core::test_support::kjv();
    let conn = db.conn();
    let sid = |sid: &str, offset: i32| chapter_at(conn, sid, offset).unwrap().map(|c| c.sid);
    assert_eq!(sid("MAL 4:6", 1).as_deref(), Some("MAT 1"));
    assert_eq!(sid("MAT 1:1", -1).as_deref(), Some("MAL 4"));
    assert_eq!(sid("GEN 1:1", -1), None);
    assert_eq!(sid("REV 22:21", 1), None);
    // Psalm 117 has two verses; its neighbours are found all the same.
    assert_eq!(sid("PSA 116:1", 1).as_deref(), Some("PSA 117"));
    assert_eq!(sid("PSA 116:1", 2).as_deref(), Some("PSA 118"));
    let short = chapter_at(conn, "PSA 117:1", 0).unwrap().unwrap();
    assert_eq!(verse_sids(&short), ["PSA 117:1", "PSA 117:2"]);
    assert_eq!(sid("XYZ 1:1", 0), None);
}

#[test]
fn the_nearest_verse_stands_in_for_a_missing_one() {
    let db = crate::core::test_support::kjv();
    let conn = db.conn();
    assert_eq!(
        nearest_sid(conn, "JHN 3:16").unwrap().as_deref(),
        Some("JHN 3:16")
    );
    // 3 John has 14 verses in the KJV.
    assert_eq!(
        nearest_sid(conn, "3JN 1:15").unwrap().as_deref(),
        Some("3JN 1:14")
    );
    // Malachi has 4 chapters; a Hebrew "MAL 5" is nearest MAL 4.
    assert_eq!(
        nearest_sid(conn, "MAL 5:1").unwrap().as_deref(),
        Some("MAL 4:1")
    );
    assert_eq!(nearest_sid(conn, "XYZ 1:1").unwrap(), None);
    assert_eq!(nearest_sid(conn, "nonsense").unwrap(), None);
}

#[test]
fn the_kjv_has_both_testaments() {
    let db = crate::core::test_support::kjv();
    assert_eq!(testaments(db.conn()).unwrap(), ["OT", "NT"]);
}

#[test]
fn the_kjv_has_notes() {
    let db = crate::core::test_support::kjv();
    assert!(has_notes(db.conn()).unwrap());
}

#[test]
fn guesses_an_abbreviation_from_capital_initials() {
    assert_eq!(guess_abbreviation("King James Version (1769)"), "KJV");
    assert_eq!(guess_abbreviation("Geneva Bible (1599)"), "GB");
    assert_eq!(guess_abbreviation("Literal Standard Version"), "LSV");
    assert_eq!(guess_abbreviation("textus receptus"), "textus receptus");
}

#[test]
fn the_bundled_kjv_is_abbreviated_kjv() {
    let db = crate::core::test_support::kjv();
    assert_eq!(module_info(db.conn()).unwrap().abbreviation, "KJV");
}
use crate::core::test_support::kjv;

fn range(from: &str, to: Option<&str>) -> RefRange {
    RefRange {
        from: from.into(),
        to: to.map(Into::into),
    }
}

#[test]
fn reads_module_info() {
    let info = module_info(kjv().conn()).unwrap();
    assert_eq!(info.name, "King James Version (1769)");
    assert_eq!(
        info.format_version,
        crate::core::modules::db::SUPPORTED_FORMAT_VERSION
    );
}

#[test]
fn the_outline_counts_every_chapters_verses() {
    let outline = book_outline(kjv().conn()).unwrap();
    assert_eq!(outline.len(), 66);
    assert_eq!(outline[0].code, "GEN");
    assert_eq!(outline[0].verses.len(), 50);
    assert_eq!(outline[0].verses[0], 31);
    let psalms = outline.iter().find(|book| book.code == "PSA").unwrap();
    assert_eq!(psalms.verses[118], 176);
    let chapters: usize = outline.iter().map(|book| book.verses.len()).sum();
    let verses: u32 = outline.iter().flat_map(|book| &book.verses).sum();
    assert_eq!((chapters, verses), (1189, 31102));
    assert_eq!(outline[65].code, "REV");
    assert_eq!(outline[65].verses.len(), 22);
}

#[test]
fn reads_books_in_order() {
    let books = books(kjv().conn()).unwrap();
    assert_eq!(books.len(), 66);
    assert_eq!(books[0].code, "GEN");
    let john = books.iter().find(|book| book.code == "JHN").unwrap();
    assert_eq!((john.toc2.as_str(), john.toc3.as_str()), ("John", "Jhn"));
    let first_kings = books.iter().find(|book| book.code == "1KI").unwrap();
    assert_eq!(
        first_kings.mt2.as_deref(),
        Some("Commonly Called the Third Book of the Kings")
    );
}

#[test]
fn finds_verses_and_paragraphs_by_sid() {
    let db = kjv();
    assert_eq!(verse_id_for_sid(db.conn(), "JHN 3:16").unwrap(), 26137);
    assert_eq!(paragraph_for_sid(db.conn(), "PSA 23:1").unwrap(), 2898);
    let missing = verse_id_for_sid(db.conn(), "XYZ 1:1").unwrap_err();
    assert!(missing.to_string().contains("XYZ 1:1"));
}

#[test]
fn paragraph_window_includes_styles_and_headings() {
    let db = kjv();
    // Psalm 23: a title (d), then one poetic line (q1) per verse.
    let window = paragraph_window(db.conn(), 2898, 1, 5).unwrap();
    let styles: Vec<&str> = window.paragraphs.iter().map(|p| p.style.as_str()).collect();
    assert_eq!(styles, ["d", "q1", "q1", "q1", "q1", "q1", "q1"]);

    let title = window.paragraphs[0]
        .heading
        .as_ref()
        .expect("Psalm 23 has a title");
    assert!(title.children.contains("Psalm"), "{}", title.children);
    assert!(window.paragraphs[0].verses.is_empty());

    let first_line = &window.paragraphs[1];
    assert_eq!(first_line.verses.len(), 1);
    assert_eq!(first_line.verses[0].sid, "PSA 23:1");
    assert!(first_line.verses[0].children.contains("LORD"));
}

#[test]
fn paragraph_window_includes_blank_stanza_breaks() {
    let db = kjv();
    let center = paragraph_for_sid(db.conn(), "PSA 1:3").unwrap();
    let window = paragraph_window(db.conn(), center, 0, 2).unwrap();
    let styles: Vec<&str> = window.paragraphs.iter().map(|p| p.style.as_str()).collect();
    assert_eq!(styles, ["q1", "b", "q1"]);
    assert!(window.paragraphs[1].verses.is_empty() && window.paragraphs[1].heading.is_none());
}

#[test]
fn paragraph_window_stops_at_the_start_of_the_module() {
    let window = paragraph_window(kjv().conn(), 1, 20, 1).unwrap();
    assert_eq!(window.paragraphs[0].id, 0);
    assert_eq!(window.paragraphs[0].verses[0].sid, "GEN 1:1");
}

/// The styles of the headings before and after each verse, by sid.
fn heading_places<'a>(
    verses: impl IntoIterator<Item = &'a VerseRow>,
) -> Vec<(String, Vec<&'a str>, Vec<&'a str>)> {
    verses
        .into_iter()
        .map(|verse| {
            (
                verse.sid.clone(),
                verse
                    .headings_before
                    .iter()
                    .map(|h| h.style.as_str())
                    .collect(),
                verse
                    .headings_after
                    .iter()
                    .map(|h| h.style.as_str())
                    .collect(),
            )
        })
        .collect()
}

#[test]
fn reference_results_carry_their_headings() {
    let db = kjv();
    let page = ref_verses(db.conn(), &[range("PSA 3:1", Some("PSA 3:2"))], 0, 10).unwrap();
    assert_eq!(
        heading_places(page.iter().map(|v| &v.verse)),
        [
            ("PSA 3:1".into(), vec!["d"], vec![]),
            ("PSA 3:2".into(), vec![], vec![])
        ]
    );
    // A search that starts after verse 1 leaves the title out.
    let page = ref_verses(db.conn(), &[range("PSA 3:2", None)], 0, 10).unwrap();
    assert!(page[0].verse.headings_before.is_empty());
    // A closing note shows after the last verse of its epistle.
    let page = ref_verses(db.conn(), &[range("ROM 16:27", None)], 0, 10).unwrap();
    assert_eq!(page[0].verse.headings_after.len(), 1);
}

#[test]
fn reference_ranges_return_verses_in_the_order_typed() {
    let db = kjv();
    let ranges = [
        range("ROM 8:1", Some("ROM 8:2")),
        range("JHN 3:16", Some("JHN 3:18")),
    ];
    let sids = ref_sids(db.conn(), &ranges).unwrap();
    assert_eq!(
        sids,
        ["ROM 8:1", "ROM 8:2", "JHN 3:16", "JHN 3:17", "JHN 3:18"]
    );
    // Pages follow the same order, across the ranges.
    let page = ref_verses(db.conn(), &ranges, 1, 2).unwrap();
    let found: Vec<(i64, &str)> = page.iter().map(|v| (v.idx, v.verse.sid.as_str())).collect();
    assert_eq!(found, [(1, "ROM 8:2"), (2, "JHN 3:16")]);
}

#[test]
fn a_verse_in_two_ranges_comes_once_where_first_named() {
    let ranges = [
        range("ROM 8:3", Some("ROM 8:5")),
        range("ROM 8:1", Some("ROM 8:4")),
    ];
    let sids = ref_sids(kjv().conn(), &ranges).unwrap();
    assert_eq!(
        sids,
        ["ROM 8:3", "ROM 8:4", "ROM 8:5", "ROM 8:1", "ROM 8:2"]
    );
}

#[test]
fn reference_ranges_cross_books() {
    let sids = ref_sids(kjv().conn(), &[range("JHN 21:25", Some("ACT 1:1"))]).unwrap();
    assert_eq!(sids, ["JHN 21:25", "ACT 1:1"]);
}

#[test]
fn reference_pages_carry_their_position() {
    let db = kjv();
    let ranges = [range("JHN 3:16", Some("JHN 3:21"))];
    let page = ref_verses(db.conn(), &ranges, 2, 3).unwrap();
    let found: Vec<(i64, &str)> = page.iter().map(|v| (v.idx, v.verse.sid.as_str())).collect();
    assert_eq!(found, [(2, "JHN 3:18"), (3, "JHN 3:19"), (4, "JHN 3:20")]);
}

/// Psalm 12's footnotes, lettered per chapter: a and b in verse 1, then
/// c, d, e, f in verses 2 to 5, none in 6, g in 7, and h in 8.
fn psalm_12_note_starts(verses: &[&VerseRow]) -> Vec<(i64, u32)> {
    verses
        .iter()
        .filter(|verse| verse.sid.starts_with("PSA 12:"))
        .map(|verse| (verse.nbr, verse.note_start))
        .collect()
}

#[test]
fn counts_footnotes_in_stored_content() {
    assert_eq!(
        count_notes(r#"["a",{"style":"f","children":[{"style":"fr","children":["1.1"]}]}]"#),
        1
    );
    assert_eq!(
        count_notes(
            r#"[{"style":"wj","children":[{"style":"f","children":[]}]},{"style":"f","children":[]}]"#
        ),
        2
    );
    assert_eq!(count_notes(r#"["no notes"]"#), 0);
    assert_eq!(count_notes("not json"), 0);
}

#[test]
fn note_starts_count_from_the_start_of_the_chapter() {
    let db = kjv();
    // A window that starts partway through Psalm 12, at verse 4.
    let center = paragraph_for_sid(db.conn(), "PSA 12:5").unwrap();
    let window = paragraph_window(db.conn(), center, 1, 3).unwrap();
    let verses: Vec<&VerseRow> = window
        .paragraphs
        .iter()
        .flat_map(|p| p.verses.iter())
        .collect();
    assert_eq!(
        psalm_12_note_starts(&verses),
        [(4, 4), (5, 5), (6, 6), (7, 6), (8, 7)]
    );
}

#[test]
fn note_starts_survive_gaps_between_reference_ranges() {
    let db = kjv();
    let ranges = [range("PSA 12:1", None), range("PSA 12:5", Some("PSA 12:6"))];
    let page = ref_verses(db.conn(), &ranges, 0, 10).unwrap();
    let verses: Vec<&VerseRow> = page.iter().map(|v| &v.verse).collect();
    assert_eq!(psalm_12_note_starts(&verses), [(1, 0), (5, 5), (6, 6)]);
}

#[test]
fn lists_a_chapters_notes_from_any_verse_in_it() {
    let db = kjv();
    let verses = chapter_notes(db.conn(), "PSA 12:6").unwrap();
    let verses: Vec<&VerseRow> = verses.iter().collect();
    // Verse 6 has no notes, so it isn't listed.
    assert_eq!(
        psalm_12_note_starts(&verses),
        [(1, 0), (2, 2), (3, 3), (4, 4), (5, 5), (7, 6), (8, 7)]
    );
    // The New Testament has no notes in this module.
    assert!(chapter_notes(db.conn(), "JHN 3:16").unwrap().is_empty());
    assert!(matches!(
        chapter_notes(db.conn(), "PSA 999:1"),
        Err(ModuleError::NotFound(_))
    ));
}

#[test]
fn reference_text_cannot_change_the_query() {
    let db = kjv();
    let sneaky = range("JHN 3:16') OR 1=1 --", None);
    assert!(ref_sids(db.conn(), &[sneaky]).is_err());
}
