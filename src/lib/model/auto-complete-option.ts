/**
 * A book (a reference), a word in the module (a word search), or a lemma
 * of a Greek Bible (every form of it: `lemma:λόγος`).
 */
export type AutoCompleteOptionType = 'ref' | 'word' | 'lemma';

export interface AutoCompleteOption {
  selected: boolean;
  /** The book's name, the word, or the lemma. */
  value: string;
  type: AutoCompleteOptionType;
  /** A book's chapters, or how many verses have the word. */
  count: number | undefined;
}
