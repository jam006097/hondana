import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const HANDLED = /generate_handler!\[([^\]]*)\]/;
const DECLARED = /APP_COMMANDS[^=]*= &\[([^\]]*)\]/;

function read(file: string): string {
  return readFileSync(new URL(`../${file}`, import.meta.url), 'utf8');
}

function namesIn(file: string, list: RegExp): string[] {
  const body = list.exec(read(file))?.[1] ?? '';
  return [...new Set(body.match(/\w+(?![\w:])/g))].sort();
}

function allowedNames(): string[] {
  const file = read('crates/desktop/capabilities/default.json');
  const { permissions } = JSON.parse(file) as { permissions: string[] };
  return permissions
    .filter((permission) => permission.startsWith('allow-'))
    .map((permission) => permission.slice('allow-'.length))
    .map((name) => name.replaceAll('-', '_'))
    .sort();
}

test('screen, app and permissions agree on every command', () => {
  const handled = namesIn('crates/desktop/src/main.rs', HANDLED);
  assert.ok(handled.length > 0);
  assert.deepEqual(namesIn('crates/desktop/build.rs', DECLARED), handled);
  assert.deepEqual(allowedNames(), handled);
  const bridge = read('crates/web/src/desktop_bridge.rs');
  const uncalled = handled.filter((name) => !bridge.includes(`"${name}"`));
  assert.deepEqual(uncalled, [], '画面から呼ばれていない');
});
