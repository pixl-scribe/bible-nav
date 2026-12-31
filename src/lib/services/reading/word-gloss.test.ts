import { describe, expect, it } from 'vitest';
import samples from '$lib/services/fixtures/sg-samples.json';
import { shortGloss, shorten } from './word-gloss';
import type {
  LexiconEntry,
  LexiconItem,
} from '$lib/services/lexicon/lexicon-service';

const entries = new Map<string, LexiconEntry>(
  samples.entries.map((row) => [
    row.key,
    { ...row, body: JSON.parse(row.body) as LexiconItem[] },
  ])
);

describe('shortGloss', () => {
  // Real Strong's Greek entries: the definition's first phrase, without
  // bracketed asides (some contain semicolons, as G3004's does).
  it("gives the first phrase of Strong's definition", () => {
    const gloss = (key: string) => shortGloss(entries.get(key));
    expect(gloss('G2784')).toBe('to herald, especially divine truth');
    expect(gloss('G3004')).toBe('properly, to "lay" forth, i.e. relate');
    expect(gloss('G1223')).toBe('through');
    expect(gloss('G3588')).toBe('the');
    expect(gloss('G2532')).toBe('and, also, even, so then, too, etc.');
    expect(gloss('G2316')).toBe('a deity, especially the supreme Divinity');
    expect(gloss('G3765')).toBe('not yet, no longer');
    expect(gloss('G4239')).toBe('mild, i.e. humble');
    expect(gloss('G3361')).toBe('not, lest');
    expect(gloss('G846')).toBe(
      'the reflexive pronoun self, used of the third person, …'
    );
  });

  it('falls back to the KJV words, and gives nothing for no entry', () => {
    const entry = entries.get('G4239')!;
    const withoutDef = {
      ...entry,
      body: entry.body.filter(
        (item) => typeof item === 'string' || item.style !== 'def'
      ),
    };
    expect(shortGloss(withoutDef)).toBe('meek');
    expect(shortGloss(undefined)).toBeUndefined();
  });
});

describe('shorten', () => {
  it('keeps short text and cuts long lists after a whole item', () => {
    expect(shorten('meek')).toBe('meek');
    expect(shorten('a, b'.repeat(1))).toBe('a, b');
    const long = Array.from({ length: 20 }, (_, i) => `word${i}`).join(', ');
    const cut = shorten(long);
    expect(cut.endsWith(', …')).toBe(true);
    expect(cut.length).toBeLessThanOrEqual(63);
  });
});
