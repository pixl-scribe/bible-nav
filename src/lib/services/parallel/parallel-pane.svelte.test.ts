import { describe, expect, test } from 'vitest';
import { ParallelPane, type LexiconTab } from './parallel-pane.svelte';

const word = (value: string, text?: string) => ({
  kind: 'strong' as const,
  value,
  word: text,
});

function lexiconTab(pane: ParallelPane): LexiconTab {
  const tab = pane.active;
  if (tab?.kind !== 'lexicon') throw new Error('no lexicon tab');
  return tab;
}

describe('lexicon tabs', () => {
  test('one tab per lexicon, opening the pane', () => {
    const pane = new ParallelPane();
    pane.openLexicon('eng_strongs_heb', word('H7225', 'beginning'));
    pane.openLexicon('eng_strongs_heb', word('H1254', 'created'));
    expect(pane.open).toBe(true);
    expect(pane.tabs).toHaveLength(1);
    expect(lexiconTab(pane).place.value).toBe('H1254');
  });

  test('Back retraces links followed inside entries', () => {
    const pane = new ParallelPane();
    pane.openLexicon('eng_strongs_heb', word('H7225', 'beginning'));
    pane.openLexicon('eng_strongs_heb', word('H7218'), true);
    pane.openLexicon('eng_strongs_heb', word('H7219'), true);
    expect(lexiconTab(pane).back.map((p) => p.value)).toEqual([
      'H7225',
      'H7218',
    ]);
    pane.lexiconBack('lexicon:eng_strongs_heb');
    expect(lexiconTab(pane).place.value).toBe('H7218');
    expect(lexiconTab(pane).back.map((p) => p.value)).toEqual(['H7225']);
  });

  test('a word from a Bible text starts the history afresh', () => {
    const pane = new ParallelPane();
    pane.openLexicon('eng_strongs_heb', word('H7225', 'beginning'));
    pane.openLexicon('eng_strongs_heb', word('H7218'), true);
    pane.openLexicon('eng_strongs_heb', word('H1254', 'created'));
    expect(lexiconTab(pane).place.value).toBe('H1254');
    expect(lexiconTab(pane).back).toEqual([]);
  });

  test('the same word again keeps its loaded headword', () => {
    const pane = new ParallelPane();
    pane.openLexicon('eng_strongs_heb', word('H7225', 'beginning'));
    lexiconTab(pane).place.headword = 'reshit';
    pane.openLexicon('eng_strongs_heb', word('H7225', 'firstfruits'));
    expect(lexiconTab(pane).place.headword).toBe('reshit');
    expect(lexiconTab(pane).place.word).toBe('firstfruits');
  });
});

describe('closing tabs', () => {
  function threeTabs(): ParallelPane {
    const pane = new ParallelPane();
    pane.openText('eng_lsv', 'JHN 1:1');
    pane.openText('eng_webster', 'JHN 1:1');
    pane.openNotes('eng_kjv', 'JHN 1:1');
    return pane;
  }
  const keys = (pane: ParallelPane) => pane.tabs.map((tab) => tab.key);

  test('the Parallel button shows and hides the pane, keeping its tabs', () => {
    const pane = threeTabs();
    pane.toggle();
    expect(pane.open).toBe(false);
    expect(keys(pane)).toHaveLength(3);
    pane.toggle();
    expect(pane.open).toBe(true);
  });

  test('an empty pane can be shown, to choose a text', () => {
    const pane = new ParallelPane();
    pane.toggle();
    expect(pane.open).toBe(true);
    expect(pane.tabs).toHaveLength(0);
  });

  test('close others keeps and selects one tab', () => {
    const pane = threeTabs();
    pane.closeOthers('text:eng_lsv');
    expect(keys(pane)).toEqual(['text:eng_lsv']);
    expect(pane.activeKey).toBe('text:eng_lsv');
    expect(pane.open).toBe(true);
  });

  test('close after keeps the tabs up to this one', () => {
    const pane = threeTabs();
    pane.closeAfter('text:eng_webster');
    expect(keys(pane)).toEqual(['text:eng_lsv', 'text:eng_webster']);
    // The selected Notes tab went, so the last one left is selected.
    expect(pane.activeKey).toBe('text:eng_webster');
  });

  test('close after keeps the selection when it stays', () => {
    const pane = threeTabs();
    pane.select('text:eng_lsv');
    pane.closeAfter('text:eng_lsv');
    expect(keys(pane)).toEqual(['text:eng_lsv']);
    expect(pane.activeKey).toBe('text:eng_lsv');
  });

  test('close all, or closing the last tab, hides the pane', () => {
    const pane = threeTabs();
    pane.closeAll();
    expect(pane.tabs).toHaveLength(0);
    expect(pane.activeKey).toBeUndefined();
    expect(pane.open).toBe(false);
    pane.openText('eng_lsv', 'JHN 1:1');
    pane.close('text:eng_lsv');
    expect(pane.open).toBe(false);
  });
});
