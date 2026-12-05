import { describe, expect, it } from 'vitest';
import { everyFormSearch, exactlySearch } from './word-search';

describe('word searches', () => {
  it('writes every form of a word', () => {
    expect(everyFormSearch('λόγος', 'G3056')).toBe('λόγος');
    expect(everyFormSearch('ἵνα τίς', 'G2443 G5101')).toBe('ἵνα τίς');
    expect(everyFormSearch('Ἄρειος Πάγος', 'G0697')).toBe(
      'lemma:"Ἄρειος Πάγος"'
    );
    expect(everyFormSearch('οὐκέτι', 'G3756 G2089')).toBe('οὐκέτι');
  });

  it('writes exactly this word', () => {
    expect(exactlySearch('λόγον')).toBe('exact:λόγον');
  });
});
