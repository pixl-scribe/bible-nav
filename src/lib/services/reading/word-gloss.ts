import { SvelteMap } from 'svelte/reactivity';
import {
  defaultLexicon,
  lookUp,
  type LexiconEntry,
  type LexiconItem,
} from '$lib/services/lexicon/lexicon-service';
import type { ModuleSummary } from '$lib/services/modules/module-folder-service.svelte';

/**
 * A short English meaning for a Strong's number, for an original-language
 * word's tooltip, from the default lexicon (Strong's): the first phrase of
 * its definition. Strong's "In the KJV" lists are alphabetical, so their
 * first words are often not the usual meaning ("ask, bid, boast" for
 * lego), and are used only when an entry has no definition.
 *
 * Looked up once per lexicon and number, then kept for the run. The first
 * look starts the lookup and gives nothing; the answer arrives in a
 * reactive map, so a tooltip reading it updates itself when it comes.
 */
const glosses = new SvelteMap<string, string>();
const asked = new Set<string>();

/** At most this long; longer lists are cut after a whole item. */
const MAX_LENGTH = 60;

export function glossOf(
  number: string,
  modules: ModuleSummary[]
): string | undefined {
  const lexicon = defaultLexicon(number, modules);
  if (!lexicon) return undefined;
  const key = `${lexicon.id}:${lexicon.version}:${number}`;
  const known = glosses.get(key);
  if (known !== undefined) return known || undefined;
  if (!asked.has(key)) {
    asked.add(key);
    // Answered later, never while the tooltip is being worked out.
    lookUp(lexicon.id, { kind: 'strong', value: number })
      .then((entries) => glosses.set(key, shortGloss(entries[0]) ?? ''))
      .catch(() => glosses.set(key, ''));
  }
  return undefined;
}

/**
 * A short meaning from the entry: its definition's first phrase (up to the
 * first semicolon), without the bracketed asides ("to herald, especially
 * divine truth" for G2784; "through" for G1223), or, with no definition,
 * the words the KJV uses for it. Undefined if it has neither.
 */
export function shortGloss(
  entry: LexiconEntry | undefined
): string | undefined {
  const text = sectionText(entry, 'def') ?? sectionText(entry, 'kjv');
  if (!text) return undefined;
  let phrase = firstPhrase(text);
  // Bracketed asides, innermost first: "(in very wide applications, ...)".
  for (let before = ''; before !== phrase;) {
    before = phrase;
    phrase = phrase.replace(/\s*\([^()]*\)/g, '');
  }
  phrase = phrase
    .replace(/\s+([,.])/g, '$1')
    .replace(/\s+/g, ' ')
    .trim()
    .replace(/(?<!\betc)[,.:]$/, '');
  return phrase ? shorten(phrase) : undefined;
}

/** Text up to its first semicolon outside brackets. */
function firstPhrase(text: string): string {
  let depth = 0;
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (c === '(') depth++;
    else if (c === ')') depth = Math.max(0, depth - 1);
    else if (c === ';' && depth === 0) return text.slice(0, i);
  }
  return text;
}

function sectionText(
  entry: LexiconEntry | undefined,
  style: string
): string | undefined {
  const section = entry?.body.find(
    (item): item is Exclude<LexiconItem, string> =>
      typeof item !== 'string' && item.style === style
  );
  const text = section ? plain(section.children).trim() : '';
  return text || undefined;
}

function plain(items: LexiconItem[]): string {
  return items
    .map((item) => (typeof item === 'string' ? item : plain(item.children)))
    .join('');
}

/** Cuts a long list after its last whole item that fits, adding "…". */
export function shorten(text: string): string {
  if (text.length <= MAX_LENGTH) return text;
  const cut = text.lastIndexOf(', ', MAX_LENGTH);
  return `${cut > 0 ? text.slice(0, cut) : text.slice(0, MAX_LENGTH).trimEnd()}, …`;
}
