/**
 * Every translation must have exactly the English keys, every message must
 * parse as ICU MessageFormat, use the same {placeholders} as the English,
 * and give every plural form its language needs (Russian: one, few, many,
 * other; Chinese, Japanese, Korean: other). docs/translating.md.
 */
/// <reference types="vite/client" />
import { describe, expect, it } from 'vitest';
import {
  type MessageFormatElement,
  TYPE,
  parse,
} from '@formatjs/icu-messageformat-parser';

const files = import.meta.glob<Record<string, string>>('./*.json', {
  eager: true,
  import: 'default',
});
const english = files['./en-US.json'];
const translations = Object.keys(files)
  .filter((file) => file !== './en-US.json')
  .map((file) => file.slice(2));
const read = (file: string): Record<string, string> => files[`./${file}`];

/** The placeholder names a message uses, sorted. */
function argumentsOf(
  elements: MessageFormatElement[],
  found = new Set<string>()
) {
  for (const element of elements) {
    if (
      element.type === TYPE.argument ||
      element.type === TYPE.number ||
      element.type === TYPE.date ||
      element.type === TYPE.time
    ) {
      found.add(element.value);
    } else if (element.type === TYPE.plural || element.type === TYPE.select) {
      found.add(element.value);
      for (const option of Object.values(element.options)) {
        argumentsOf(option.value, found);
      }
    } else if (element.type === TYPE.tag) {
      argumentsOf(element.children, found);
    }
  }
  return found;
}

/** Each plural in a message, with the forms it gives. */
function pluralsOf(elements: MessageFormatElement[], found: string[][] = []) {
  for (const element of elements) {
    if (element.type === TYPE.plural) {
      found.push(Object.keys(element.options));
      for (const option of Object.values(element.options)) {
        pluralsOf(option.value, found);
      }
    } else if (element.type === TYPE.select) {
      for (const option of Object.values(element.options)) {
        pluralsOf(option.value, found);
      }
    }
  }
  return found;
}

describe.each(translations)('%s', (file) => {
  const messages = read(file);
  const locale = file.replace(/\.json$/, '');

  it('has exactly the English keys', () => {
    expect(Object.keys(messages).sort()).toEqual(Object.keys(english).sort());
  });

  it('uses the same placeholders as the English in every message', () => {
    for (const [key, message] of Object.entries(messages)) {
      const wanted = [...argumentsOf(parse(english[key]))].sort();
      const used = [...argumentsOf(parse(message))].sort();
      expect({ key, used }).toEqual({ key, used: wanted });
    }
  });

  // The pseudo-locale copies English plurals, so it's left out here.
  it.skipIf(locale === 'en-XA')(
    'gives every plural form the language needs',
    () => {
      const needed = new Intl.PluralRules(locale).resolvedOptions()
        .pluralCategories;
      for (const [key, message] of Object.entries(messages)) {
        for (const forms of pluralsOf(parse(message))) {
          const missing = needed.filter((form) => !forms.includes(form));
          expect({ key, missing }).toEqual({ key, missing: [] });
        }
      }
    }
  );
});
