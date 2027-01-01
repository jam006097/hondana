import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const STYLE_FILE = new URL('../crates/web/style.css', import.meta.url);
const STYLE = readFileSync(STYLE_FILE, 'utf8');

function declarationOf(selector: string, property: string): string | undefined {
  for (const rule of STYLE.split('}')) {
    const [head, body] = rule.split('{');
    if (head === undefined || body === undefined) continue;
    const selectors = head.split(',').map((part) => part.trim());
    if (!selectors.includes(selector)) continue;
    const pattern = `(?:^|;)\\s*${property}\\s*:\\s*([^;]+)`;
    const found = new RegExp(pattern).exec(body);
    if (found?.[1]) return found[1].trim();
  }
  return undefined;
}

function resolved(value: string): string {
  return value.replace(/var\((--[\w-]+)\)/g, (_, name: string) => {
    const defined = new RegExp(`${name}\\s*:\\s*([^;]+);`).exec(STYLE);
    assert.ok(defined?.[1], `${name} が見つからない`);
    return resolved(defined[1]);
  });
}

function layers(shadow: string): string[] {
  const out: string[] = [];
  let depth = 0;
  let current = '';
  for (const ch of shadow) {
    depth += ch === '(' ? 1 : ch === ')' ? -1 : 0;
    if (ch === ',' && depth === 0) {
      out.push(current.trim());
      current = '';
    } else {
      current += ch;
    }
  }
  out.push(current.trim());
  return out;
}

function blurOf(layer: string): number {
  const lengths = layer
    .replace(/rgba?\([^)]*\)|hsla?\([^)]*\)|light-dark\([^)]*\)/g, '')
    .split(/\s+/)
    .filter((token) => /^-?[\d.]+(px)?$/.test(token));
  return Number.parseFloat(lengths[2] ?? '0');
}

test('shelf covers draw no blurred shadow, which slowed big shelves', () => {
  const shadow = declarationOf('.cover', 'box-shadow');
  assert.ok(shadow, '.cover の box-shadow が見つからない');
  const blurs = layers(resolved(shadow)).map(blurOf);
  assert.ok(blurs.length > 0);
  assert.deepEqual(
    blurs.filter((blur) => blur > 0),
    [],
    `ぼかしのある影: ${resolved(shadow)}`,
  );
});

test('the check finds a blurred shadow when there is one', () => {
  assert.equal(blurOf('0 4px 10px rgb(0 0 0 / 12%)'), 10);
  assert.equal(blurOf('0 0 0 0.5px rgb(0 0 0 / 10%)'), 0);
  assert.deepEqual(layers('0 1px 1px rgb(0 0 0 / 8%), 0 4px 10px red'), [
    '0 1px 1px rgb(0 0 0 / 8%)',
    '0 4px 10px red',
  ]);
});
