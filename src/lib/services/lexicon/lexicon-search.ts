/**
 * Searching a Bible from a lexicon entry (decided 2026-12-02): an entry of
 * Strong's Greek or Liddell and Scott offers "Every form in the TR", with
 * how many verses it finds, opening in a new search tab. Only "every form":
 * a headword is a dictionary form, not a word as printed. Offered only when
 * the search finds something, so it never opens empty.
 */
import { invoke } from '@tauri-apps/api/core';
import type { ModuleSummary } from '$lib/services/modules/module-folder-service.svelte';
import type { LexiconEntry, LexiconPlace } from './lexicon-service';
import { lemmaSearch } from '$lib/services/reading/bible-text-service.svelte';

/** A search an entry offers: in which Bible, what, and how many verses. */
export interface LexiconSearch {
  moduleId: string;
  /** The Bible's short name, such as "TR". */
  abbreviation: string;
  search: string;
  verses: number;
}

/** The Greek Bible searched from lexicons: the TR, else any Greek Bible. */
export function greekBible(
  modules: ModuleSummary[]
): ModuleSummary | undefined {
  const greek = modules.filter(
    (m) => m.moduleType === 'bible' && m.languageCode === 'grc'
  );
  return greek.find((m) => m.id === 'grc_scrivener') ?? greek[0];
}

/**
 * A headword as a lemma: Liddell and Scott's asterisk (a form not found in
 * use) and homograph digits left out, in NFC like the TR's lemmas.
 */
export function headwordLemma(headword: string): string {
  return headword.replace(/[*\d]/g, '').trim().normalize('NFC');
}

/**
 * What to search for an entry: a Greek Strong's number by number (every TR
 * word carries Robinson's), else a Greek headword as a lemma, spelled
 * exactly as the TR's lemmas are (πρᾶος isn't πραΰς: then nothing).
 */
export async function lexiconSearch(
  place: LexiconPlace,
  entry: LexiconEntry | undefined,
  modules: ModuleSummary[]
): Promise<LexiconSearch | undefined> {
  const bible = greekBible(modules);
  if (!bible) return undefined;
  const found = (search: string, verses: number) =>
    verses > 0
      ? {
          moduleId: bible.id,
          abbreviation: bible.abbreviation,
          search,
          verses,
        }
      : undefined;
  if (place.kind === 'strong') {
    if (!place.value.startsWith('G')) return undefined;
    const sids = await invoke<string[]>('text_sids', {
      moduleId: bible.id,
      search: place.value,
    });
    return found(place.value, sids.length);
  }
  if (entry?.headwordLang !== 'grc') return undefined;
  const lemma = headwordLemma(entry.headword);
  if (!lemma) return undefined;
  // Lemmas with the same letters come first, so the exact one is among
  // the first few if the TR has it.
  const suggestions = await invoke<{ lemma: string; verses: number }[]>(
    'lemma_suggestions',
    { moduleId: bible.id, prefix: lemma, limit: 20 }
  );
  const exact = suggestions.find((s) => s.lemma === lemma);
  return exact ? found(lemmaSearch(lemma), exact.verses) : undefined;
}

/**
 * Opening a search from a lexicon tab: the tab sends this event up to its
 * search (search-view.svelte), which opens a new search tab beside itself.
 */
export const OPEN_SEARCH_EVENT = 'open-search';

export interface OpenSearchRequest {
  moduleId: string;
  search: string;
}

export function requestSearch(from: HTMLElement, request: OpenSearchRequest) {
  from.dispatchEvent(
    new CustomEvent<OpenSearchRequest>(OPEN_SEARCH_EVENT, {
      bubbles: true,
      detail: request,
    })
  );
}
