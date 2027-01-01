//! The names a reader may type for each book: English names and common
//! abbreviations, matched without regard to case, spaces or full stops
//! ("1 Cor.", "1cor", "I Corinthians", "First Corinthians"). Numbered books
//! list their names without the number; `ORDINALS` gives its spellings.

/// A book: its USX code, its number if it shares a name with others (the
/// 1 in 1 John), and its names in lower case.
pub struct BookNames {
    pub code: &'static str,
    pub ordinal: u8,
    pub names: &'static [&'static str],
}

/// How a book's number may be written: "1", "i", "first", "1st".
pub const ORDINALS: &[(u8, &[&str])] = &[
    (1, &["1", "i", "first", "1st"]),
    (2, &["2", "ii", "second", "2nd"]),
    (3, &["3", "iii", "third", "3rd"]),
];

/// Every book, in canonical order (the same order as `versification`).
pub const BOOKS: &[BookNames] = &[
    BookNames {
        code: "GEN",
        ordinal: 0,
        names: &["genesis", "gen", "ge", "gn"],
    },
    BookNames {
        code: "EXO",
        ordinal: 0,
        names: &["exodus", "exod", "exo", "ex"],
    },
    BookNames {
        code: "LEV",
        ordinal: 0,
        names: &["leviticus", "lev", "le", "lv"],
    },
    BookNames {
        code: "NUM",
        ordinal: 0,
        names: &["numbers", "num", "nu", "nm"],
    },
    BookNames {
        code: "DEU",
        ordinal: 0,
        names: &["deuteronomy", "deut", "deu", "dt"],
    },
    BookNames {
        code: "JOS",
        ordinal: 0,
        names: &["joshua", "josh", "jos", "jsh"],
    },
    BookNames {
        code: "JDG",
        ordinal: 0,
        names: &["judges", "judg", "jdg", "jg", "jdgs"],
    },
    BookNames {
        code: "RUT",
        ordinal: 0,
        names: &["ruth", "rut", "ru", "rth"],
    },
    BookNames {
        code: "1SA",
        ordinal: 1,
        names: &["samuel", "sam", "sa", "sm"],
    },
    BookNames {
        code: "2SA",
        ordinal: 2,
        names: &["samuel", "sam", "sa", "sm"],
    },
    BookNames {
        code: "1KI",
        ordinal: 1,
        names: &["kings", "kgs", "ki", "kin", "kngs"],
    },
    BookNames {
        code: "2KI",
        ordinal: 2,
        names: &["kings", "kgs", "ki", "kin", "kngs"],
    },
    BookNames {
        code: "1CH",
        ordinal: 1,
        names: &["chronicles", "chron", "chr", "ch"],
    },
    BookNames {
        code: "2CH",
        ordinal: 2,
        names: &["chronicles", "chron", "chr", "ch"],
    },
    BookNames {
        code: "EZR",
        ordinal: 0,
        names: &["ezra", "ezr"],
    },
    BookNames {
        code: "NEH",
        ordinal: 0,
        names: &["nehemiah", "neh", "ne"],
    },
    BookNames {
        code: "EST",
        ordinal: 0,
        names: &["esther", "esth", "est", "es"],
    },
    BookNames {
        code: "JOB",
        ordinal: 0,
        names: &["job", "jb"],
    },
    BookNames {
        code: "PSA",
        ordinal: 0,
        names: &["psalms", "psalm", "pss", "ps", "psa", "psm", "pslm"],
    },
    BookNames {
        code: "PRO",
        ordinal: 0,
        names: &["proverbs", "prov", "pro", "pr", "prv"],
    },
    BookNames {
        code: "ECC",
        ordinal: 0,
        names: &[
            "ecclesiastes",
            "eccles",
            "eccl",
            "ecc",
            "ec",
            "qoh",
            "qoheleth",
        ],
    },
    BookNames {
        code: "SNG",
        ordinal: 0,
        names: &["song of solomon", "song of songs", "song", "sos", "sng"],
    },
    BookNames {
        code: "ISA",
        ordinal: 0,
        names: &["isaiah", "isa", "is"],
    },
    BookNames {
        code: "JER",
        ordinal: 0,
        names: &["jeremiah", "jer", "je", "jr"],
    },
    BookNames {
        code: "LAM",
        ordinal: 0,
        names: &["lamentations", "lam", "la"],
    },
    BookNames {
        code: "EZK",
        ordinal: 0,
        names: &["ezekiel", "ezek", "eze", "ezk"],
    },
    BookNames {
        code: "DAN",
        ordinal: 0,
        names: &["daniel", "dan", "da", "dn"],
    },
    BookNames {
        code: "HOS",
        ordinal: 0,
        names: &["hosea", "hos", "ho"],
    },
    BookNames {
        code: "JOL",
        ordinal: 0,
        names: &["joel", "jl", "jol"],
    },
    BookNames {
        code: "AMO",
        ordinal: 0,
        names: &["amos", "am", "amo"],
    },
    BookNames {
        code: "OBA",
        ordinal: 0,
        names: &["obadiah", "obad", "oba", "ob"],
    },
    BookNames {
        code: "JON",
        ordinal: 0,
        names: &["jonah", "jon", "jnh"],
    },
    BookNames {
        code: "MIC",
        ordinal: 0,
        names: &["micah", "mic"],
    },
    BookNames {
        code: "NAM",
        ordinal: 0,
        names: &["nahum", "nah", "na", "nam"],
    },
    BookNames {
        code: "HAB",
        ordinal: 0,
        names: &["habakkuk", "hab"],
    },
    BookNames {
        code: "ZEP",
        ordinal: 0,
        names: &["zephaniah", "zeph", "zep", "zp"],
    },
    BookNames {
        code: "HAG",
        ordinal: 0,
        names: &["haggai", "hag", "hg"],
    },
    BookNames {
        code: "ZEC",
        ordinal: 0,
        names: &["zechariah", "zech", "zec", "zc"],
    },
    BookNames {
        code: "MAL",
        ordinal: 0,
        names: &["malachi", "mal"],
    },
    BookNames {
        code: "MAT",
        ordinal: 0,
        names: &["matthew", "matt", "mat", "mt"],
    },
    BookNames {
        code: "MRK",
        ordinal: 0,
        names: &["mark", "mrk", "mk", "mr"],
    },
    BookNames {
        code: "LUK",
        ordinal: 0,
        names: &["luke", "luk", "lk"],
    },
    BookNames {
        code: "JHN",
        ordinal: 0,
        names: &["john", "jhn", "joh", "jn"],
    },
    BookNames {
        code: "ACT",
        ordinal: 0,
        names: &["acts", "act", "ac"],
    },
    BookNames {
        code: "ROM",
        ordinal: 0,
        names: &["romans", "rom", "ro", "rm"],
    },
    BookNames {
        code: "1CO",
        ordinal: 1,
        names: &["corinthians", "cor", "co"],
    },
    BookNames {
        code: "2CO",
        ordinal: 2,
        names: &["corinthians", "cor", "co"],
    },
    BookNames {
        code: "GAL",
        ordinal: 0,
        names: &["galatians", "gal", "ga"],
    },
    BookNames {
        code: "EPH",
        ordinal: 0,
        names: &["ephesians", "ephes", "eph"],
    },
    BookNames {
        code: "PHP",
        ordinal: 0,
        names: &["philippians", "phil", "php"],
    },
    BookNames {
        code: "COL",
        ordinal: 0,
        names: &["colossians", "col"],
    },
    BookNames {
        code: "1TH",
        ordinal: 1,
        names: &["thessalonians", "thess", "thes", "th"],
    },
    BookNames {
        code: "2TH",
        ordinal: 2,
        names: &["thessalonians", "thess", "thes", "th"],
    },
    BookNames {
        code: "1TI",
        ordinal: 1,
        names: &["timothy", "tim", "ti"],
    },
    BookNames {
        code: "2TI",
        ordinal: 2,
        names: &["timothy", "tim", "ti"],
    },
    BookNames {
        code: "TIT",
        ordinal: 0,
        names: &["titus", "tit"],
    },
    BookNames {
        code: "PHM",
        ordinal: 0,
        names: &["philemon", "philem", "phm", "phlm"],
    },
    BookNames {
        code: "HEB",
        ordinal: 0,
        names: &["hebrews", "heb"],
    },
    BookNames {
        code: "JAS",
        ordinal: 0,
        names: &["james", "jas", "jam", "jm"],
    },
    BookNames {
        code: "1PE",
        ordinal: 1,
        names: &["peter", "pet", "pe", "pt"],
    },
    BookNames {
        code: "2PE",
        ordinal: 2,
        names: &["peter", "pet", "pe", "pt"],
    },
    BookNames {
        code: "1JN",
        ordinal: 1,
        names: &["john", "jhn", "joh", "jn", "jo"],
    },
    BookNames {
        code: "2JN",
        ordinal: 2,
        names: &["john", "jhn", "joh", "jn", "jo"],
    },
    BookNames {
        code: "3JN",
        ordinal: 3,
        names: &["john", "jhn", "joh", "jn", "jo"],
    },
    BookNames {
        code: "JUD",
        ordinal: 0,
        names: &["jude", "jud", "jd"],
    },
    BookNames {
        code: "REV",
        ordinal: 0,
        names: &["revelation", "revelations", "rev", "re", "rv"],
    },
];
