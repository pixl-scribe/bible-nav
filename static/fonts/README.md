# Fonts bundled with Bible Nav

Bible Nav carries its own fonts, so its text and its Hebrew and Greek look
the same on every computer, including a live system with few fonts
installed. Each is its designers' own web-font file, unchanged: under the
SIL Open Font License, a converted or subset font would count as a
Modified Version and could not keep its name (IBM Plex reserves the name
"Plex"). See `docs/style-guide.md` for where each is used.

| Font | File | From | SHA-256 |
|---|---|---|---|
| Ezra SIL 2.51 (Biblical Hebrew, with points and cantillation) | `ezra-sil/SILEOT.woff` | `EzraSIL-2.51-web.zip`, software.sil.org/ezra (zip SHA-256 `7c19544c173c91e6ac47f605dae2cfa7e61e428abdafe27cf3f225fec4406357`) | `c5b6a195d770b98a576969e550f4395283086ef63769118d4ff5d0a3d28afd2e` |
| Gentium Book 7.000, Regular (polytonic Greek) | `gentium-book/GentiumBook-Regular.woff2` | `GentiumBook-7.000.zip`, software.sil.org/gentium (zip SHA-256 `fa4e35bcea62dd68befabf4bb7c2765aacd2691f51ec8ae008f5f913ef49f419`) | `302f8139d9e15b4ef719241c5d633565b06247787b11db4b650fccc0910633ea` |
| EB Garamond, variable weight, upright and italic (Bible text, and Greek) | `eb-garamond/EBGaramond[wght].woff2`, `eb-garamond/EBGaramond-Italic[wght].woff2` | github.com/octaviopardo/EBGaramond12, commit `106a4a6d377987459ae5e68673a4570f13b957fb`, `fonts/webfonts/` | `7667eac47b012e7f92c14e2ec8b41d3b850e1e8d49e0db45f7417517866fb78a`, `1a980db8b87916a047a8dc7a71dce9af787eed141a55bb229146ad5fc8b8c223` |
| IBM Plex Sans 1.3.6, Regular, Medium and Bold (the interface) | `ibm-plex-sans/IBMPlexSans-Regular.woff2`, `-Medium.woff2`, `-Bold.woff2` | release `@ibm/plex-sans@1.3.6` of github.com/IBM/plex, `ibm-plex-sans.zip` (SHA-256 `a52bd405930040a6bfdb5c8aff67f1b7205538999986e2186d8f8895ca6a5de1`), `fonts/complete/woff2/` | `78efbe80177406a1b80d5925e706e3366290bf0d5309d7b0bd2d7f0d607f3c4c`, `0497fab52b9c10f9efbec00be509b16d449a1e277098f03af929ef1e7cbddb54`, `0ee7512b5d3b040fe7c0b874df0965b357777d3929f627dfea202ff63834d05d` |
| Grenze Gotisch, Medium (versals) | `grenze-gotisch/GrenzeGotisch-Medium.woff2` | github.com/Omnibus-Type/Grenze-Gotisch, commit `7b5eac166bc3b2a519f98b5c124cb7a11670cc7b`, `fonts/webfonts/` | `634ff96dab7d17073e0978c8d5599c0745504b1a9cc9a6f1d4bb8b2ca89cecaf` |

Licences: Ezra SIL is under the SIL Open Font License 1.1, with its Hebrew
layout code under the MIT/X11 License (`ezra-sil/Licenses.txt`); Gentium Book
is under the SIL Open Font License 1.1 (`gentium-book/OFL.txt`). Each
folder keeps the font's FONTLOG. EB Garamond (`eb-garamond/OFL.txt`), IBM
Plex Sans (`ibm-plex-sans/LICENSE.txt`, Reserved Font Name "Plex") and
Grenze Gotisch (`grenze-gotisch/OFL.txt`) are under the SIL Open Font
License 1.1; their projects publish no FONTLOG.

`src/app.css` gives each font a `unicode-range`, so it draws only Hebrew or
Greek, and everything else keeps the app's usual font.

Checked 2026-11-18 against every Hebrew and Greek character in the sources:
Gentium Book has all 193 Greek characters used by Strong's Greek and the
Textus Receptus (eBible grctr); Ezra SIL has 85 of the 87 Hebrew characters
used by Strong's Hebrew, the Westminster Leningrad Codex (eBible hboWLC) and
Sefaria's BDB. The two it lacks, WIDE HE and WIDE TAV (U+FB23, U+FB28), occur
once, in BDB entry BDB05416, and fall back to a system font.

Checked 2026-12-05 against every character in the TR (grc_scrivener 1.0.0,
221 characters) and the KJV, LSV and Webster modules: EB Garamond upright
has them all, so it can set the Greek text too; its italic lacks only
GREEK SMALL LETTER STIGMA (U+03DB), which is never set in italic. IBM Plex
Sans has no polytonic Greek (no breathings or accents), so where it is
used, Greek falls back to Gentium Book.
