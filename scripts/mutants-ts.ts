import { spawn } from 'node:child_process';
import {
  cpSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from 'node:fs';
import { availableParallelism, tmpdir } from 'node:os';
import path from 'node:path';

interface Mutant {
  file: string;
  name: string;
  source: string;
}

const PROGRAMS = 'store-scripts';
const KNOWN = 'docs/equivalent-mutants-ts.txt';
const TESTS = ['--test', `${PROGRAMS}/**/*.test.ts`];
const TIME_LIMIT = 20_000;
const CHANGES: [RegExp, string][] = [
  [/===/g, '!=='],
  [/!==/g, '==='],
  [/&&/g, '||'],
  [/\|\|/g, '&&'],
  [/ >= /g, ' > '],
  [/ < /g, ' <= '],
  [/ <= /g, ' < '],
  [/ > /g, ' >= '],
  [/\btrue\b/g, 'false'],
  [/\bfalse\b/g, 'true'],
  [/ \+= 1/g, ' += 2'],
  [/throw new (\w+)\([^;]*\);/g, ';'],
  [/\.trim\(\)/g, ''],
  [/startsWith/g, 'endsWith'],
  [/endsWith/g, 'startsWith'],
  [/if \(!/g, 'if ('],
  [/\? '/g, "? 'x"],
];

function mutantsOf(file: string): Mutant[] {
  const source = readFileSync(file, 'utf8');
  const mutants = CHANGES.flatMap(([from, to]) =>
    [...source.matchAll(from)].map(({ 0: old, index }) => {
      const rest = source.slice(index + old.length);
      const line = source.slice(0, index).split('\n').at(-1) ?? '';
      const after = rest.split('\n')[0] ?? '';
      const name = `${file}: ${`${line}[${old} → ${to}]${after}`.trim()}`;
      const changed = old.replace(from, to);
      return { file, name, source: source.slice(0, index) + changed + rest };
    }),
  );
  return mutants.filter(({ name }) => !name.startsWith(`${file}: export type`));
}

function testsPass(folder: string): Promise<boolean> {
  const options = {
    cwd: folder,
    stdio: 'ignore',
    timeout: TIME_LIMIT,
  } as const;
  return new Promise((resolve) => {
    spawn(process.execPath, TESTS, options).on('close', (code) => {
      resolve(code === 0);
    });
  });
}

async function survivorsIn(folder: string, left: Mutant[]): Promise<string[]> {
  const survived: string[] = [];
  for (let next = left.pop(); next; next = left.pop()) {
    const file = path.join(folder, next.file);
    const original = readFileSync(file, 'utf8');
    writeFileSync(file, next.source);
    if (await testsPass(folder)) {
      survived.push(next.name);
    }
    writeFileSync(file, original);
  }
  return survived;
}

function copyIn(work: string, name: string): string {
  const folder = path.join(work, name);
  cpSync(PROGRAMS, path.join(folder, PROGRAMS), { recursive: true });
  cpSync('package.json', path.join(folder, 'package.json'));
  symlinkSync(path.resolve('node_modules'), path.join(folder, 'node_modules'));
  return folder;
}

async function tryAll(work: string): Promise<string[]> {
  const files = readdirSync(PROGRAMS, { recursive: true, encoding: 'utf8' })
    .filter((file) => /^(shared|stores)\/.*\.ts$/.test(file))
    .filter((file) => !/\.test\.ts$|testing\.ts$/.test(file))
    .map((file) => path.join(PROGRAMS, file));
  const mutants = files.flatMap(mutantsOf);
  const folders = Array.from({ length: availableParallelism() }, (_, n) =>
    copyIn(work, String(n)),
  );
  if (!(await testsPass(folders[0] ?? ''))) {
    return ['何も壊さなくてもテストが落ちるので、測れません'];
  }
  console.log(`${String(mutants.length)} 通りに壊します`);
  const found = folders.map((folder) => survivorsIn(folder, mutants));
  return (await Promise.all(found)).flat();
}

const work = mkdtempSync(path.join(tmpdir(), 'mutants-'));
const known = new Set(readFileSync(KNOWN, 'utf8').split('\n'));
const missed = (await tryAll(work)).filter((name) => !known.has(name));
rmSync(work, { recursive: true });
if (missed.length > 0) {
  console.log(`テストが気づかない変更があります:\n${missed.sort().join('\n')}`);
  process.exit(1);
}
console.log('テストが気づかない変更はありません');
