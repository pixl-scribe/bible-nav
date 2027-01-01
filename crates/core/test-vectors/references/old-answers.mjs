// Today's search logic (search-parser.ts and osis-to-ranges.ts), run on
// every case, with bible-passage-reference-parser 4.0.0.
import { readFileSync, writeFileSync } from 'node:fs';
const [, , pkg, codesYaml, casesFile, outFile] = process.argv;
const { bcv_parser } = await import(pkg + '/esm/bcv_parser.js');
const langEn = await import(pkg + '/esm/lang/en.js');
const bookCodes = Object.fromEntries(readFileSync(codesYaml, 'utf8').split('\n')
  .filter((l) => l.includes(': ')).map((l) => l.split(': ').map((s) => s.trim())));
function parser(c) { const b = new bcv_parser(langEn); b.set_options({ versification_system: 'kjv', osis_compaction_strategy: c, book_alone_strategy: 'full' }); return b; }
function pointSid(osis) { if (osis.includes('-') || osis.includes(',')) return undefined; const [book, chapter = '1', verse = '1'] = osis.split('.'); const code = bookCodes[book]; return code ? `${code} ${chapter}:${verse}` : undefined; }
function coversAll(search, found) { let rest = search; for (const { indices } of [...found].reverse()) rest = rest.slice(0, indices[0]) + rest.slice(indices[1]); return !/[\p{L}\p{N}]/u.test(rest); }
function parseSearch(search) {
  if (/["\u201C\u201D]/.test(search)) return { searchType: 'text', text: search.trim() };
  const parsed = parser('b').parse(search);
  const compact = coversAll(search, parsed.osis_and_indices()) ? parsed.osis() : '';
  if (compact) { const sid = pointSid(compact); if (sid) return { searchType: 'point', sid }; return { searchType: 'ref', osis: parser('bcv').parse(search).osis() }; }
  return { searchType: 'text', text: search };
}
function osisToSid(osis) { const [book, chapter, verse] = osis.split('.'); const code = bookCodes[book]; if (!code || !/^\d+$/.test(chapter ?? '') || !/^\d+$/.test(verse ?? '')) return undefined; return `${code} ${chapter}:${verse}`; }
function osisToRanges(osis) { return osis.split(',').map((part) => { const [f, t] = part.trim().split('-'); const from = osisToSid(f); if (!from) return undefined; if (t === undefined) return { from }; const to = osisToSid(t); return to ? { from, to } : undefined; }).filter(Boolean); }
const out = [];
for (const input of readFileSync(casesFile, 'utf8').split('\n').filter((l) => l.length)) {
  const r = parseSearch(input);
  if (r.searchType === 'point') out.push({ input, kind: 'point', sid: r.sid });
  else if (r.searchType === 'ref') out.push({ input, kind: 'passages', ranges: osisToRanges(r.osis) });
  else out.push({ input, kind: 'words' });
}
writeFileSync(outFile, JSON.stringify(out));
console.log(out.length, 'answers');
