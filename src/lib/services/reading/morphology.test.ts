import { describe, expect, it } from 'vitest';
import messages from '../../../locales/en-US.json';
import tags from '$lib/services/fixtures/robinson-tags.json';
import { describeMorph } from './morphology';

/** The English strings, with {name} values put in, as svelte-i18n does. */
function t(key: string, options?: { values?: Record<string, string> }) {
  const message = (messages as Record<string, string>)[key];
  if (message === undefined) throw new Error(`no message ${key}`);
  return message.replace(
    /\{(\w+)\}/g,
    (_, name: string) => options?.values?.[name] ?? `{${name}}`
  );
}

describe('describeMorph', () => {
  it('says a finite verb, a participle and an infinitive', () => {
    expect(describeMorph('V-IAI-3S', t)).toBe(
      'verb · imperfect active indicative · 3rd person singular'
    );
    expect(describeMorph('V-RPP-ASF', t)).toBe(
      'verb · perfect passive participle · accusative singular feminine'
    );
    expect(describeMorph('V-2AAN', t)).toBe(
      'verb · second aorist active infinitive'
    );
    expect(describeMorph('V-RAN-ATT', t)).toBe(
      'verb · perfect active infinitive · Attic form'
    );
    expect(describeMorph('V-2RAI-3P-ATT', t)).toBe(
      'verb · second perfect active indicative · 3rd person plural · Attic form'
    );
  });

  it('says declined words and their notes', () => {
    expect(describeMorph('N-ASF', t)).toBe(
      'noun · accusative singular feminine'
    );
    expect(describeMorph('N-PRI', t)).toBe('noun · proper name, not declined');
    expect(describeMorph('A-NUI-ABB', t)).toBe(
      'adjective · number, not declined · written with letters as a numeral'
    );
    expect(describeMorph('A-ASM-C', t)).toBe(
      'adjective · accusative singular masculine · comparative'
    );
    expect(describeMorph('P-1NS', t)).toBe(
      'personal pronoun · 1st person · nominative singular'
    );
    expect(describeMorph('P-GSM', t)).toBe(
      'personal pronoun · genitive singular masculine'
    );
    expect(describeMorph('F-2ASM-K', t)).toBe(
      'reflexive pronoun · 2nd person · accusative singular masculine · joined with καί (crasis)'
    );
    expect(describeMorph('S-2SNPM', t)).toBe(
      'possessive pronoun · thy, thine · nominative plural masculine'
    );
    expect(describeMorph('ADV-I', t)).toBe('adverb · interrogative');
    expect(describeMorph('PREP', t)).toBe('preposition');
  });

  it('joins parsings with "or" and parts with "+"', () => {
    expect(describeMorph('V-PAI-2P|V-PAM-2P', t)).toBe(
      'verb · present active indicative · 2nd person plural or verb · present active imperative · 2nd person plural'
    );
    expect(describeMorph('PRT-N+ADV', t)).toBe('particle · negative + adverb');
  });

  it("says every code in Scrivener's TR", () => {
    const unsaid = (tags as string[]).filter(
      (tag) => describeMorph(tag, t) === undefined
    );
    expect(unsaid).toEqual([]);
  });

  it('says nothing for what is not a code', () => {
    for (const code of ['', 'V', 'V-ZZZ-3S', 'N-QSF', 'N-ASF-ZZ', 'XYZ']) {
      expect(describeMorph(code, t)).toBeUndefined();
    }
  });
});
