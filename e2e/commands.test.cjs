const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const read = (file) => fs.readFileSync(path.join(__dirname, '..', file), 'utf8');
const names = (text, pattern) => [...new Set([...text.matchAll(pattern)].map((m) => m[1]))].sort();

test('the screen, the app and its permissions agree on every command', () => {
  const shell = read('crates/desktop/src/main.rs');
  const handled = names(shell.match(/generate_handler!\[([^\]]*)\]/)[1], /(\w+)/g);
  const declared = names(read('crates/desktop/build.rs').match(/APP_COMMANDS[^=]*= &\[([^\]]*)\]/)[1], /"(\w+)"/g);
  const allowed = JSON.parse(read('crates/desktop/capabilities/default.json'))
    .permissions.filter((p) => p.startsWith('allow-'))
    .map((p) => p.slice('allow-'.length).replaceAll('-', '_'))
    .sort();
  const bridge = read('crates/web/src/desktop_bridge.rs');
  assert.ok(handled.length > 0);
  assert.deepEqual(declared, handled);
  assert.deepEqual(allowed, handled);
  for (const command of handled) {
    assert.ok(bridge.includes(`"${command}"`), `画面から呼ばれていない: ${command}`);
  }
});
