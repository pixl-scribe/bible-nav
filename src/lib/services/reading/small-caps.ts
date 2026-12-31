/**
 * The divine name (`nd`) in small capitals, as printed Bibles set "LORD".
 * The KJV writes it in capitals, which CSS small caps leave alone, so each
 * word's capitals after its first are marked to be drawn as small capitals
 * (the font's `c2sc`); lowercase letters ("Jah", "LORD’s") are drawn as
 * small capitals by `font-variant-caps`. Splitting never adds or drops a
 * character, so the verse still reads exactly as its text.
 */

export interface CapsPart {
  text: string;
  /** Capitals to draw as small capitals. */
  small: boolean;
}

const CAPITALS_AFTER_FIRST = /(?<=\p{Lu})\p{Lu}+/gu;

/** `text` in pieces, with each word's capitals after its first marked. */
export function splitCapitals(text: string): CapsPart[] {
  const parts: CapsPart[] = [];
  let last = 0;
  for (const match of text.matchAll(CAPITALS_AFTER_FIRST)) {
    const start = match.index ?? 0;
    if (start > last)
      parts.push({ text: text.slice(last, start), small: false });
    parts.push({ text: match[0], small: true });
    last = start + match[0].length;
  }
  if (last < text.length) parts.push({ text: text.slice(last), small: false });
  return parts;
}
