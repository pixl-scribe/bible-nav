// The pseudolocale tool accents everything outside {placeholders}, including
// ICU's plural keyword "other" between a plural's forms ("ōţĥēŕ {"), which
// breaks every plural message. Put the keyword back after each run.
import { readFileSync, writeFileSync } from 'node:fs';

const file = 'src/locales/en-XA.json';
const text = readFileSync(file, 'utf8');
writeFileSync(file, text.replaceAll('} ōţĥēŕ {', '} other {'));
