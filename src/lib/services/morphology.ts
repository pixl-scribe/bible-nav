/**
 * Maurice Robinson's grammar codes (the TR's `morph`) said in plain words,
 * for a word's tooltip: "V-IAI-3S" is "verb · imperfect active indicative ·
 * 3rd person singular". Every word comes from the translation files
 * (`morph.*`), so the order and words can follow each language.
 *
 * A code is a part of speech, then its details, joined by hyphens:
 * - a verb: tense (2 = second aorist, perfect...), voice, mood; then person
 *   and number, or for a participle case, number and gender (V-RPP-ASF);
 *   an infinitive has neither (V-PAN);
 * - a declined word: case, number and gender (N-ASF, T-NPM), or a kind of
 *   indeclinable word (N-PRI, A-NUI); a personal pronoun of the first or
 *   second person gives person, case and number (P-1NS); a reflexive gives
 *   person first (F-2ASM); a possessive gives the owner's person and
 *   number, then case, number and gender (S-1SGSN, "my");
 * - then perhaps a note: comparative, superlative, negative, interrogative,
 *   joined with kai (crasis), Attic form, abbreviated.
 *
 * Where Robinson gives two possible parsings they're joined by `|` ("or"),
 * and the parts of a word he counts as two by `+`.
 */

type Translate = (
  key: string,
  options?: { values?: Record<string, string> }
) => string;

/** Parts of speech with no further detail but a possible note (ADV-I). */
const PLAIN = new Set([
  'ADV',
  'CONJ',
  'COND',
  'PRT',
  'PREP',
  'INJ',
  'ARAM',
  'HEB',
]);
/** Declined words: case, number and gender follow. */
const DECLINED = new Set([
  'N',
  'A',
  'T',
  'R',
  'C',
  'D',
  'K',
  'I',
  'X',
  'Q',
  'F',
  'S',
  'P',
]);
const CASES = 'NVGDA';
const NUMBERS = 'SP';
const GENDERS = 'MFN';
const PERSONS = '123';
const TENSES = 'PIFARL';
const VOICES = 'AMPEDON';
const MOODS = 'ISOMNP';
/** Notes at the end of a code. */
const NOTES = new Set(['S', 'C', 'N', 'I', 'K', 'ATT', 'ABB']);
/** Kinds of indeclinable words. */
const INDECLINABLE = new Set(['PRI', 'NUI', 'LI', 'OI']);

const SEPARATOR = ' · ';

/**
 * A code in plain words, or undefined if it isn't one of Robinson's (the
 * caller then shows nothing rather than a guess).
 */
export function describeMorph(code: string, t: Translate): string | undefined {
  const alternatives = code.split('|').map((alternative) => {
    const parts = alternative.split('+').map((part) => describeOne(part, t));
    return parts.every((part) => part !== undefined)
      ? parts.join(t('morph.and'))
      : undefined;
  });
  return alternatives.every((alternative) => alternative !== undefined)
    ? alternatives.join(t('morph.or'))
    : undefined;
}

function describeOne(code: string, t: Translate): string | undefined {
  const [pos, ...rest] = code.split('-');
  if (PLAIN.has(pos)) {
    if (rest.length > 1) return undefined;
    const out = [t(`morph.pos.${pos}`)];
    if (rest.length === 1) {
      const note = noteOf(rest[0], t);
      if (!note) return undefined;
      out.push(note);
    }
    return out.join(SEPARATOR);
  }
  if (pos === 'V') return describeVerb(rest, t);
  if (DECLINED.has(pos)) return describeDeclined(pos, rest, t);
  return undefined;
}

function noteOf(note: string, t: Translate): string | undefined {
  return NOTES.has(note) ? t(`morph.note.${note}`) : undefined;
}

/** "accusative singular feminine" from "ASF". */
function caseNumberGender(code: string, t: Translate): string | undefined {
  const [c, n, g] = code;
  if (
    code.length !== 3 ||
    !CASES.includes(c) ||
    !NUMBERS.includes(n) ||
    !GENDERS.includes(g)
  ) {
    return undefined;
  }
  return t('morph.case-number-gender', {
    values: {
      case: t(`morph.case.${c}`),
      number: t(`morph.number.${n}`),
      gender: t(`morph.gender.${g}`),
    },
  });
}

function personNumber(person: string, number: string, t: Translate) {
  if (!PERSONS.includes(person) || !NUMBERS.includes(number)) return undefined;
  return t('morph.person-number', {
    values: {
      person: t(`morph.person.${person}`),
      number: t(`morph.number.${number}`),
    },
  });
}

function describeDeclined(
  pos: string,
  rest: string[],
  t: Translate
): string | undefined {
  const [detail, note, ...more] = rest;
  if (!detail || more.length > 0) return undefined;
  const out = [t(`morph.pos.${pos}`)];
  if (INDECLINABLE.has(detail)) {
    out.push(t(`morph.indeclinable.${detail}`));
  } else if (pos === 'S') {
    // Possessive: the owner's person and number, then the word's own
    // case, number and gender ("my", genitive singular neuter).
    const owner = detail.slice(0, 2);
    const own = caseNumberGender(detail.slice(2), t);
    if (detail.length !== 5 || !PERSONS.includes(owner[0]) || !own) {
      return undefined;
    }
    if (!NUMBERS.includes(owner[1])) return undefined;
    out.push(t(`morph.owner.${owner}`), own);
  } else if (pos === 'F') {
    // Reflexive: person, then case, number and gender.
    const person = detail[0];
    const own = caseNumberGender(detail.slice(1), t);
    if (detail.length !== 4 || !PERSONS.includes(person) || !own) {
      return undefined;
    }
    out.push(t(`morph.person.${person}`), own);
  } else if (pos === 'P' && PERSONS.includes(detail[0])) {
    // A first or second person pronoun: person, case and number.
    const [person, c, n] = detail;
    if (detail.length !== 3 || !CASES.includes(c) || !NUMBERS.includes(n)) {
      return undefined;
    }
    out.push(
      t(`morph.person.${person}`),
      t('morph.case-number', {
        values: {
          case: t(`morph.case.${c}`),
          number: t(`morph.number.${n}`),
        },
      })
    );
  } else {
    const own = caseNumberGender(detail, t);
    if (!own) return undefined;
    out.push(own);
  }
  if (note !== undefined) {
    const said = noteOf(note, t);
    if (!said) return undefined;
    out.push(said);
  }
  return out.join(SEPARATOR);
}

function describeVerb(rest: string[], t: Translate): string | undefined {
  const [form, detail, note, ...more] = rest;
  if (!form || more.length > 0) return undefined;
  const second = form.startsWith('2');
  const [tense, voice, mood] = second ? form.slice(1) : form;
  if (
    form.length !== (second ? 4 : 3) ||
    !TENSES.includes(tense) ||
    !VOICES.includes(voice) ||
    !MOODS.includes(mood)
  ) {
    return undefined;
  }
  const out = [
    t('morph.pos.V'),
    t('morph.tense-voice-mood', {
      values: {
        tense: t(`morph.tense.${second ? '2' : ''}${tense}`),
        voice: t(`morph.voice.${voice}`),
        mood: t(`morph.mood.${mood}`),
      },
    }),
  ];
  // What follows the form: person and number for a finite verb, case,
  // number and gender for a participle, nothing for an infinitive; and
  // perhaps a note ("Attic form"), which an infinitive has in place of
  // the detail.
  let tail = [detail, note].filter((part) => part !== undefined);
  if (mood === 'N') {
    if (tail.length > 1) return undefined;
  } else {
    const [first, ...after] = tail;
    const said =
      mood === 'P'
        ? caseNumberGender(first ?? '', t)
        : first?.length === 2
          ? personNumber(first[0], first[1], t)
          : undefined;
    if (!said) return undefined;
    out.push(said);
    tail = after;
  }
  for (const part of tail) {
    const said = noteOf(part, t);
    if (!said) return undefined;
    out.push(said);
  }
  return out.join(SEPARATOR);
}
