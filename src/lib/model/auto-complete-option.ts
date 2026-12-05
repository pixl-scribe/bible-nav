/**
 * A book (a reference), a word in the module (a word search), or, in a
 * Greek Bible, a dictionary form (every form of it: `λόγος`) or a form
 * (exactly it: `exact:λογον`).
 */
export type AutoCompleteOptionType = 'ref' | 'word' | 'lemma' | 'exact';

export interface AutoCompleteOption {
  selected: boolean;
  /** The book's name, the word, or the lemma. */
  value: string;
  type: AutoCompleteOptionType;
  /** A book's chapters, or how many verses have the word. */
  count: number | undefined;
}
