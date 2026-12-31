import { describe, expect, test } from 'vitest';
import { greekBible, headwordLemma } from './lexicon-search';
import type { ModuleSummary } from '$lib/services/modules/module-folder-service.svelte';

const greek = (...points: number[]) => String.fromCodePoint(...points);
/** λόγος with tonos (NFC), and with oxia, as Strong's Greek writes it. */
const LOGOS = greek(0x3bb, 0x3cc, 0x3b3, 0x3bf, 0x3c2);
const LOGOS_OXIA = greek(0x3bb, 0x1f79, 0x3b3, 0x3bf, 0x3c2);

function bible(id: string, languageCode: string): ModuleSummary {
  return {
    id,
    name: id,
    abbreviation: id,
    moduleType: 'bible',
    hasNotes: false,
    testaments: ['NT'],
    lookups: [],
    version: '1.0.0',
    file: `${id}-1.0.0.db`,
    description: '',
    language: '',
    languageCode,
    license: '',
    builtIn: false,
    textVerified: false,
    older: [],
  };
}

describe('greekBible', () => {
  test('prefers the TR among Greek Bibles', () => {
    const found = greekBible([
      bible('eng_kjv', 'eng'),
      bible('grc_other', 'grc'),
      bible('grc_scrivener', 'grc'),
    ]);
    expect(found?.id).toBe('grc_scrivener');
  });

  test('else any Greek Bible, and none without one', () => {
    expect(greekBible([bible('grc_other', 'grc')])?.id).toBe('grc_other');
    expect(greekBible([bible('eng_kjv', 'eng')])).toBeUndefined();
  });
});

describe('headwordLemma', () => {
  test("drops LS's asterisk and homograph digits", () => {
    expect(headwordLemma(`*${LOGOS}2`)).toBe(LOGOS);
  });

  test('is NFC, as the TR lemmas are', () => {
    expect(headwordLemma(LOGOS_OXIA)).toBe(LOGOS);
  });
});
