import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { basename, dirname, join } from 'node:path';
import type { Layers } from './layer-rules.ts';
import { CRATES, FOLDERS, MODULES, WEB_MAY_USE } from './layer-rules.ts';

const LIST = ['ls-files', '-co', '--exclude-standard', '--'];
const TEST_ONLY = 'dev-dependencies';
const SECTION = /^\s*\[([^\]]+)\]/;
const OWN_CRATE = /hondana-(\w+)|\bpath\s*=\s*["'][^"']*?([\w-]+)\/?["']/g;
const IMPORT = /(?:from|import|require)\s*\(?\s*['"`](\.[^'"`]+)/g;
const RUST_PATH =
  /\b(crate|(?:self::)?super(?:::super)*|self)::(\{[^;]*?\}(?=;)|\w+)/g;
const FROM_APPLICATION =
  /\bhondana_application\b(?:::(\{[^;]*?\}(?=;)|\w+|\*))?/g;
const HIDDEN_PATH = /\b(crate|super|self) as\b|#\[path|\binclude!/;
const problems: string[] = [];

function filesIn(...patterns: string[]): string[] {
  const listed = execFileSync('git', [...LIST, ...patterns], {
    encoding: 'utf8',
  });
  return [...new Set(listed.split('\n'))].filter((f) => existsSync(f)).sort();
}

function check(rules: Layers, from: string, to: string, where: string): void {
  const allowed = rules[from];
  if (!allowed) {
    problems.push(`${where}: 置き場所が決まっていません（${from}）`);
  } else if (from !== to && !allowed.includes(to)) {
    problems.push(`${where}: ${from} から ${to} へは参照できません`);
  }
}

function checkNoCircle(rules: Layers, name: string): void {
  const done = new Set<string>();
  const visit = (unit: string, path: string[]): void => {
    if (path.includes(unit)) {
      problems.push(
        `${name}: 輪になっています（${[...path, unit].join(' → ')}）`,
      );
    } else if (!done.has(unit)) {
      rules[unit]?.forEach((next) => {
        visit(next, [...path, unit]);
      });
      done.add(unit);
    }
  };
  Object.keys(rules).forEach((unit) => {
    visit(unit, []);
  });
}

function neededBy(file: string): string[] {
  let section = '';
  return read(file)
    .split('\n')
    .flatMap((line) => {
      section = SECTION.exec(line)?.[1] ?? section;
      return section.includes('dependencies') ? cratesIn(line, section) : [];
    });
}

function cratesIn(line: string, section: string): string[] {
  return [...line.matchAll(OWN_CRATE)]
    .map(([, name, folder]) => name ?? folder ?? '')
    .filter((name) => section !== TEST_ONLY || name !== 'testkit');
}

function checkCrates(): void {
  for (const file of filesIn('crates/*/Cargo.toml')) {
    const crate = basename(dirname(file));
    for (const needed of [crate, ...neededBy(file)]) {
      check(CRATES, crate, needed, file);
    }
  }
}

function read(file: string): string {
  return readFileSync(file, 'utf8');
}

function longestIn(rules: Layers, path: string): string | undefined {
  return Object.keys(rules)
    .filter((unit) => path === unit || path.startsWith(`${unit}/`))
    .sort((a, b) => b.length - a.length)[0];
}

function checkFolders(): void {
  for (const file of filesIn('*.ts')) {
    const from = longestIn(FOLDERS, file) ?? dirname(file);
    check(FOLDERS, from, from, file);
    for (const [, target = ''] of read(file).matchAll(IMPORT)) {
      const reached = join(dirname(file), target);
      check(FOLDERS, from, longestIn(FOLDERS, reached) ?? reached, file);
    }
  }
}

function firstNames(group: string): string[] {
  if (!group.startsWith('{')) {
    return [group];
  }
  const flat = group.slice(1, -1).replaceAll(/\{[^{}]*\}/g, '');
  return flat
    .split(',')
    .map((part) => part.trim().split('::')[0] ?? '')
    .filter(Boolean);
}

function moduleBase(module: string, start: string): string {
  if (start === 'crate') {
    return '';
  }
  const ups = start.split('::').filter((step) => step === 'super').length;
  return module
    .split('/')
    .slice(0, -ups || undefined)
    .join('/');
}

function reachedFrom(module: string, source: string): string[] {
  return [...source.matchAll(RUST_PATH)].flatMap(([, start = '', group = '']) =>
    firstNames(group).map((name) => join(moduleBase(module, start), name)),
  );
}

function unitOf(rules: Layers, path: string): string {
  const unit = longestIn(rules, path) ?? longestIn(rules, dirname(path));
  return unit ?? `crate::${path}`;
}

function checkRustFile(rules: Layers, file: string, module: string): void {
  const from = longestIn(rules, module) ?? module;
  check(rules, from, from, file);
  if (HIDDEN_PATH.test(read(file))) {
    problems.push(`${file}: どのモジュールを使うか見えない書き方です`);
  }
  for (const reached of reachedFrom(module, read(file))) {
    check(rules, from, unitOf(rules, reached), file);
  }
}

function checkModules(): void {
  for (const [crate, rules] of Object.entries(MODULES)) {
    const root = `crates/${crate}/src/`;
    for (const file of filesIn(`${root}*.rs`)) {
      const module = file.slice(root.length).replace(/\.rs$/, '');
      if (module !== 'lib' && module !== 'main') {
        checkRustFile(rules, file, module);
      }
    }
    checkNoCircle(rules, crate);
  }
}

function webUsesOf(module: string, source: string): string[] {
  const allowed = WEB_MAY_USE[module] ?? WEB_MAY_USE['*'] ?? [];
  return [...source.matchAll(FROM_APPLICATION)].flatMap(([, group]) => {
    const names = group === undefined ? ['*'] : firstNames(group);
    return names.filter((name) => !allowed.includes(name));
  });
}

function checkWebUses(): void {
  const root = 'crates/web/src/';
  for (const file of filesIn(`${root}*.rs`)) {
    const module = file.slice(root.length).replace(/\.rs$/, '');
    for (const name of webUsesOf(module, read(file))) {
      problems.push(
        `${file}: web から application の ${name} は使えません（使えるのは scripts/layer-rules.ts の WEB_MAY_USE のユースケースだけ）`,
      );
    }
  }
}

checkCrates();
checkFolders();
checkWebUses();
checkModules();
checkNoCircle(CRATES, 'crates');
checkNoCircle(FOLDERS, 'folders');
if (problems.length > 0) {
  console.log(
    '制約違反: 層の決まり（scripts/layer-rules.ts）に合わない参照です。',
  );
  console.log('表を広げる前に、共通の部分を下の層へ移せないか考えてください。');
  console.log([...new Set(problems)].join('\n'));
  process.exit(1);
}
