#!/usr/bin/env python3
"""
Writes search-forms.json: test cases for the search index's word rules
(docs/search-index.md), worked out here independently of the app's Rust,
with Python's unicodedata. The Greek words are taken from the TR's own USX,
never typed. Run from the workspace root:

    python3 -I bible-nav/crates/core/test-vectors/search-forms/make-vectors.py
"""
import json
import re
import sys
import unicodedata
from pathlib import Path

USX = Path('bible-nav-modules/assets/grc_scrivener')
OUT = Path(__file__).with_name('search-forms.json')


def plain(text):
    """Decompose, keep letters only (no marks), lower case, sigma for final sigma."""
    out = ''
    for ch in unicodedata.normalize('NFD', text):
        if unicodedata.category(ch)[0] != 'L':
            continue
        out += ch.lower()
    return out.replace('\N{GREEK SMALL LETTER FINAL SIGMA}', '\N{GREEK SMALL LETTER SIGMA}')


LATIN = {
    'α': 'a', 'β': 'b', 'γ': 'g', 'δ': 'd', 'ε': 'e', 'ζ': 'z', 'η': 'e', 'θ': 'th',
    'ι': 'i', 'κ': 'k', 'λ': 'l', 'μ': 'm', 'ν': 'n', 'ξ': 'x', 'ο': 'o', 'π': 'p',
    'ρ': 'r', 'σ': 's', 'τ': 't', 'υ': 'u', 'φ': 'ph', 'χ': 'ch', 'ψ': 'ps', 'ω': 'o',
}
LATIN = {unicodedata.normalize('NFC', k): v for k, v in LATIN.items()}


def latin(plain_form):
    """A plain Greek form in Latin letters; gamma before a velar is n."""
    out = ''
    for i, ch in enumerate(plain_form):
        after = plain_form[i + 1:i + 2]
        if ch == 'γ' and after in ('γ', 'κ', 'ξ', 'χ'):
            out += 'n'
        else:
            out += LATIN.get(ch, '')  # other letters (stigma) have no key
    return out


def typed(word):
    """What a reader types in Latin letters, as a key."""
    s = ''.join(ch for ch in unicodedata.normalize('NFD', word.lower())
                if unicodedata.category(ch)[0] == 'L')
    s = s.replace('kh', 'ch').replace('f', 'ph').replace('y', 'u')
    s = re.sub(r'c(?!h)', 'k', s)
    s = re.sub(r'(?<![tpc])h', '', s)
    s = re.sub(r'g(?=g|k|x|ch)', 'n', s)
    return s


def main():
    words = {}
    for f in sorted(USX.glob('*.usx')):
        for m in re.finditer(r'<char style="w"[^>]*>([^<]+)<', f.read_text('utf-8')):
            words.setdefault(m.group(1), None)
    # A spread of cases: breathings, iota subscript, diaeresis, capitals,
    # final sigma, gamma before a velar, theta/phi/chi/psi, elision, stigma.
    wanted = ['Βίβλος', 'Ἀβραάμ', 'ᾠδαῖς', 'Ἐφεσίνης', 'ἄγγελος', 'ἐγκαταλείπω',
              'Χριστοῦ', 'ψυχή', 'θεός', 'φῶς', 'ῥῆμα', 'Ναΐν', 'ἤ', 'ἡ', 'ὁδόν',
              'χξϛ', 'Ἡρῴδου', 'υἱοῦ', 'ΚΑΙ', 'δι᾽', 'ἐξ', 'σπλάγχνα']
    cases = []
    for w in wanted:
        key = unicodedata.normalize('NFC', w)
        found = next((x for x in words if unicodedata.normalize('NFC', x) == key
                      or x.startswith(key)), None)
        if found is None:
            print(f'not in the TR, left out: {w!r}', file=sys.stderr)
            continue
        cases.append({'word': found, 'plain': plain(found), 'latin': latin(plain(found))})
    # Words with marks that aren't letters or accents: elision, and the
    # grave accent (as on the article before another word).
    for mark in ('\N{GREEK KORONIS}', '\N{RIGHT SINGLE QUOTATION MARK}', '\N{COMBINING GRAVE ACCENT}'):
        found = next((x for x in words if mark in unicodedata.normalize('NFD', x)), None)
        if found:
            cases.append({'word': found, 'plain': plain(found), 'latin': latin(plain(found))})
    typed_cases = [{'typed': t, 'key': typed(t)} for t in
                   ['logos', 'Logos', 'hodos', 'odos', 'aggelos', 'angelos', 'christos',
                    'khristos', 'psuche', 'psyche', 'psychē', 'theos', 'phos', 'fos',
                    'rhema', 'Rhēma', 'kai', 'cai', 'arche', 'ekklesia', 'ecclesia']]
    OUT.write_text(json.dumps({
        'note': 'Expected values computed by make-vectors.py (Python unicodedata), independently of the app; Greek words copied from the TR USX.',
        'words': cases,
        'typed': typed_cases,
    }, ensure_ascii=False, indent=2) + '\n', 'utf-8')
    print(f'{len(cases)} words, {len(typed_cases)} typed keys')


main()
