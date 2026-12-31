import { lemmaSearch } from '$lib/services/reading/bible-text-service.svelte';

/**
 * The searches a Greek word's menu writes into the search box
 * (docs/search-index.md): what the reader could also type.
 */

/**
 * Every form of the word: its dictionary form, `λόγος`. A word counted as two (ἱνατί,
 * ἵνα + τίς, one lemma per Strong's number) searches for verses with both
 * lemmas; a one-number name of two words (Ἄρειος Πάγος) is one lemma.
 */
export function everyFormSearch(lemma: string, strong: string): string {
  const lemmas = lemma.split(' ');
  const numbers = strong.trim().split(/\s+/);
  if (lemmas.length > 1 && lemmas.length === numbers.length) {
    return lemmas.map(lemmaSearch).join(' ');
  }
  return lemmaSearch(lemma);
}

/** Exactly this word, spelled as printed: `exact:λόγον`. */
export function exactlySearch(word: string): string {
  return `exact:${word}`;
}
