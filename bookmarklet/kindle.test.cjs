const test = require('node:test');
const assert = require('node:assert/strict');
const { hondanaRunKindle } = require('./kindle.js');

function fakeEnv(overrides) {
  const calls = { posted: [], alerts: [], copied: [], fetched: [], opened: [] };
  const target = { postMessage: (text, origin) => calls.posted.push({ text, origin }) };
  const env = {
    hostname: 'read.amazon.co.jp',
    fetchJson: async (path) => {
      calls.fetched.push(path);
      return path.includes('paginationToken=t2')
        ? { itemsList: [{ asin: 'B000000002', title: '二冊目', authors: 'B', extra: 'x' }] }
        : { itemsList: [{ asin: 'B000000001', title: '一冊目', authors: 'A', percentageRead: 10 }], paginationToken: 't2' };
    },
    open: (url, name) => {
      calls.opened.push({ url, name });
      return target;
    },
    copy: async (text) => calls.copied.push(text),
    alert: (message) => calls.alerts.push(message),
    setInterval: (fn) => {
      fn();
      return 1;
    },
    clearInterval: () => {},
    ...overrides,
  };
  return { env, calls };
}

test('collects every page and posts one payload to the app origin', async () => {
  const { env, calls } = fakeEnv();
  const result = await hondanaRunKindle('https://hondana.example', env);
  assert.equal(result, 'sent');
  assert.equal(calls.fetched.length, 2);
  assert.deepEqual(calls.opened, [{ url: 'https://hondana.example/#import', name: 'hondana-import' }]);
  const payload = JSON.parse(calls.posted[0].text);
  assert.equal(calls.posted[0].origin, 'https://hondana.example');
  assert.deepEqual(payload.format, 'hondana-import');
  assert.deepEqual(payload.store, 'kindle');
  assert.deepEqual(payload.items.map((i) => i.title), ['一冊目', '二冊目']);
  assert.equal('extra' in payload.items[1], false);
});

test('opens the app window before any request so the popup is not blocked', async () => {
  const order = [];
  const { env } = fakeEnv({
    open: () => {
      order.push('open');
      return { postMessage: () => {} };
    },
    fetchJson: async () => {
      order.push('fetch');
      return { itemsList: [] };
    },
  });
  await hondanaRunKindle('https://hondana.example', env);
  assert.deepEqual(order, ['open', 'fetch']);
});

test('does nothing outside the Kindle library page', async () => {
  const { env, calls } = fakeEnv({ hostname: 'www.amazon.co.jp' });
  const result = await hondanaRunKindle('https://hondana.example', env);
  assert.equal(result, 'wrong-page');
  assert.equal(calls.fetched.length, 0);
  assert.equal(calls.opened.length, 0);
});

test('falls back to the clipboard when the window cannot be opened', async () => {
  const { env, calls } = fakeEnv({ open: () => null });
  const result = await hondanaRunKindle('https://hondana.example', env);
  assert.equal(result, 'copied');
  assert.equal(JSON.parse(calls.copied[0]).items.length, 2);
});

test('reports a failure instead of throwing', async () => {
  const { env, calls } = fakeEnv({
    fetchJson: async () => {
      throw new Error('HTTP 403');
    },
  });
  const result = await hondanaRunKindle('https://hondana.example', env);
  assert.equal(result, 'failed');
  assert.match(calls.alerts[0], /HTTP 403/);
});
