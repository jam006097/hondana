import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';

const WIDEST_LINE = 80;
const WIDE_RANGES = [
  '\u1100-\u115f\u2e80-\ua4cf\uac00-\ud7a3\uf900-\ufaff',
  '\ufe30-\ufe6f\uff00-\uff60\uffe0-\uffe6',
  '\u{1f300}-\u{1faff}\u{20000}-\u{3fffd}',
];
const WIDE = new RegExp(`[${WIDE_RANGES.join('')}]`, 'u');
const LETTERS = new Intl.Segmenter('ja');
const LINK = /https?:\/\/[^\s"'`)]*/g;
const LITERAL = /"[^"]*"|'[^']*'|`[^`]*`/g;
const LIST = ['ls-files', '-co', '--exclude-standard', '--'];

function widthOf(line: string): number {
  return [...LETTERS.segment(line)].reduce(
    (sum, { segment }) => sum + (WIDE.test(segment) ? 2 : 1),
    0,
  );
}

function withoutWording(line: string): string {
  return line
    .replace(LINK, '')
    .replace(LITERAL, (text) => (WIDE.test(text) ? '' : text));
}

function tooWide(line: string): boolean {
  return (
    widthOf(line) > WIDEST_LINE && widthOf(withoutWording(line)) > WIDEST_LINE
  );
}

function wideLinesOf(file: string): string[] {
  return readFileSync(file, 'utf8')
    .split('\n')
    .flatMap((line, index) =>
      tooWide(line) ? [`${file}:${String(index + 1)}: ${line.trim()}`] : [],
    );
}

const files = execFileSync('git', [...LIST, '*.rs', '*.ts'], {
  encoding: 'utf8',
});
const found = files.split('\n').filter(Boolean).flatMap(wideLinesOf);
if (found.length > 0) {
  console.log(`制約違反: 1行は${String(WIDEST_LINE)}桁まで（日本語は2桁）`);
  console.log(found.join('\n'));
  process.exitCode = 1;
}
