import { describe, expect, test } from 'vitest';
import {
  type LexiconPlace,
  defaultLexicon,
  normalizeStrong,
  strongNumbers,
  wordLexicons,
} from './lexicon-service';
import type { ModuleSummary } from '$lib/services/modules/module-folder-service.svelte';

describe("Strong's numbers", () => {
  // The same cases as the generator's strong-number.test.ts and the Rust
  // side's lexicon.rs.
  test('each spelling has one normal form', () => {
    expect(normalizeStrong('H0430')).toBe('H430');
    expect(normalizeStrong('H430')).toBe('H430');
    expect(normalizeStrong('G0026')).toBe('G26');
    expect(normalizeStrong('g26')).toBe('G26');
    expect(normalizeStrong('H1234A')).toBe('H1234a');
    expect(normalizeStrong(' H7225 ')).toBe('H7225');
  });

  test('anything else is not a number', () => {
    for (const raw of ['', 'H', 'H0', 'X12', '7225', 'H12ab', 'H-1']) {
      expect(normalizeStrong(raw)).toBeUndefined();
    }
  });
});

function module(id: string, lookups: string[]): ModuleSummary {
  return {
    id,
    name: id,
    abbreviation: id,
    moduleType: lookups.length ? 'lexicon' : 'bible',
    hasNotes: false,
    testaments: [],
    lookups,
    version: '1.0.0',
    file: `${id}-1.0.0.db`,
    description: '',
    language: 'English',
    languageCode: 'eng',
    license: '',
    builtIn: false,
    textVerified: false,
    older: [],
  };
}

describe('which lexicon a number opens', () => {
  const kjv = module('eng_kjv', []);
  const bdb = module('eng_bdb', ['strong:H']);
  const sh = module('eng_strongs_heb', ['strong:H']);

  test("Strong's own dictionary first, then any that knows the numbers", () => {
    expect(defaultLexicon('H7225', [kjv, bdb, sh])?.id).toBe('eng_strongs_heb');
    expect(defaultLexicon('H7225', [kjv, bdb])?.id).toBe('eng_bdb');
  });

  test('none for numbers no lexicon knows', () => {
    expect(defaultLexicon('G26', [kjv, bdb, sh])).toBeUndefined();
    expect(defaultLexicon('H7225', [kjv])).toBeUndefined();
  });
});

describe('strongNumbers', () => {
  test('reads one number or several, normalized', () => {
    expect(strongNumbers('G0846')).toEqual(['G846']);
    expect(strongNumbers('G3756 G2089')).toEqual(['G3756', 'G2089']);
  });

  test('gives nothing if any number cannot be read', () => {
    expect(strongNumbers('G3756 x')).toEqual([]);
    expect(strongNumbers('')).toEqual([]);
  });
});

describe("the lexicons a word's menu offers", () => {
  // λόγος, built from code points (never retype accented Greek).
  const logos = String.fromCodePoint(0x3bb, 0x3cc, 0x3b3, 0x3bf, 0x3c2);
  const tr = module('grc_scrivener', []);
  const sg = module('eng_strongs_grc', ['strong:G']);
  const ls = module('eng_middle_liddell', ['lemma:grc', 'strong:G']);
  const sh = module('eng_strongs_heb', ['strong:H']);

  /** A lexicon that has only the places listed, and records what it was
   *  asked. */
  function lexiconsHaving(has: Record<string, string[]>) {
    const asked: string[] = [];
    const ask = async (id: string, place: LexiconPlace) => {
      asked.push(`${id} ${place.kind}:${place.value}`);
      return (has[id] ?? []).includes(`${place.kind}:${place.value}`);
    };
    return { asked, ask };
  }

  test("Strong's first, then Liddell and Scott by the dictionary form", async () => {
    const { ask } = lexiconsHaving({
      eng_strongs_grc: ['strong:G3056'],
      eng_middle_liddell: [`lemma:${logos}`],
    });
    const found = await wordLexicons(
      'G3056',
      logos,
      'x',
      [ls, tr, sh, sg],
      ask
    );
    expect(found.map((f) => [f.id, f.place.kind])).toEqual([
      ['eng_strongs_grc', 'strong'],
      ['eng_middle_liddell', 'lemma'],
    ]);
  });

  test('a headword lexicon falls back to the number', async () => {
    const { ask } = lexiconsHaving({
      eng_strongs_grc: ['strong:G3056'],
      eng_middle_liddell: ['strong:G3056'],
    });
    const found = await wordLexicons('G3056', logos, 'x', [sg, ls], ask);
    expect(found[1].place).toMatchObject({ kind: 'strong', value: 'G3056' });
  });

  test('a lexicon without the word is not offered', async () => {
    const { ask } = lexiconsHaving({ eng_strongs_grc: ['strong:G3056'] });
    const found = await wordLexicons('G3056', logos, 'x', [sg, ls], ask);
    expect(found.map((f) => f.id)).toEqual(['eng_strongs_grc']);
  });

  test('a word counted as two is asked by number only', async () => {
    const { asked, ask } = lexiconsHaving({});
    await wordLexicons('G2443', `${logos} ${logos}`, 'x', [ls], ask);
    expect(asked).toEqual(['eng_middle_liddell strong:G2443']);
  });

  test('a Hebrew number never asks a Greek-only lexicon', async () => {
    const { asked, ask } = lexiconsHaving({});
    await wordLexicons('H7225', '', 'x', [sg, sh], ask);
    expect(asked).toEqual(['eng_strongs_heb strong:H7225']);
  });
});
