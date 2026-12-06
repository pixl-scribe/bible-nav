import { describe, expect, it } from 'vitest';
import { splitCapitals } from './small-caps';

describe('splitCapitals', () => {
  it('keeps the first capital and marks the rest', () => {
    expect(splitCapitals('LORD')).toEqual([
      { text: 'L', small: false },
      { text: 'ORD', small: true },
    ]);
  });

  it('leaves lowercase letters and punctuation alone', () => {
    expect(splitCapitals('LORD’s')).toEqual([
      { text: 'L', small: false },
      { text: 'ORD', small: true },
      { text: '’s', small: false },
    ]);
    expect(splitCapitals('Jah')).toEqual([{ text: 'Jah', small: false }]);
  });

  it('treats each word on its own', () => {
    expect(splitCapitals('the LORD GOD ').map((p) => p.text)).toEqual([
      'the L',
      'ORD',
      ' G',
      'OD',
      ' ',
    ]);
  });

  it('never changes the text', () => {
    for (const text of ['LORD', 'GOD', 'JEHOVAH', 'Lord', '', 'A', 'I AM']) {
      expect(
        splitCapitals(text)
          .map((part) => part.text)
          .join('')
      ).toBe(text);
    }
  });
});
