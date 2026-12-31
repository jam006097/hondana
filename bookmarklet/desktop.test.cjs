const test = require('node:test');
const assert = require('node:assert/strict');
const { hondanaCollectForDesktop, hondanaDesktopProbe } = require('./desktop.js');
const { HONDANA_KINDLE_SPEC } = require('./kindle.js');
const { HONDANA_KOBO_SPEC } = require('./kobo.js');

function kindleEnv(overrides) {
  return {
    hostname: 'read.amazon.co.jp',
    pathname: '/kindle-library',
    fetchJson: async () => ({ itemsList: [{ asin: 'B000000001', title: '架空の本', authors: '山田 太郎' }] }),
    ...overrides,
  };
}

test('nothing has been collected before the app asks', () => {
  assert.equal(hondanaDesktopProbe({}), 'null');
});

test('a collected list is left on the page for the app to pick up', async () => {
  const page = {};
  const result = await hondanaCollectForDesktop(page, kindleEnv(), HONDANA_KINDLE_SPEC);
  assert.equal(result, 'done');
  const probe = JSON.parse(hondanaDesktopProbe(page));
  assert.equal(probe.state, 'done');
  const payload = JSON.parse(probe.payload);
  assert.equal(payload.store, 'kindle');
  assert.deepEqual(payload.items.map((i) => i.title), ['架空の本']);
});

test('the app sees that collecting is still running', async () => {
  const page = {};
  let release;
  const pending = hondanaCollectForDesktop(
    page,
    kindleEnv({ fetchJson: () => new Promise((resolve) => (release = resolve)) }),
    HONDANA_KINDLE_SPEC,
  );
  assert.deepEqual(JSON.parse(hondanaDesktopProbe(page)), { state: 'running' });
  release({ itemsList: [] });
  await pending;
  assert.equal(JSON.parse(hondanaDesktopProbe(page)).state, 'done');
});

test('a page that is not the library asks to log in and open the shelf first', async () => {
  const page = {};
  const env = kindleEnv({ hostname: 'www.amazon.co.jp', fetchJson: async () => assert.fail('must not fetch') });
  assert.equal(await hondanaCollectForDesktop(page, env, HONDANA_KINDLE_SPEC), 'wrong-page');
  assert.deepEqual(JSON.parse(hondanaDesktopProbe(page)), {
    state: 'failed',
    message: 'ログインしたあと、本棚のページを開いてから読み込んでください',
  });
});

test('kobo needs its library path, not just its host', async () => {
  const page = {};
  const env = { hostname: 'books.rakuten.co.jp', pathname: '/', fetchJson: async () => assert.fail('must not fetch') };
  assert.equal(await hondanaCollectForDesktop(page, env, HONDANA_KOBO_SPEC), 'wrong-page');
});

test('a failed request is reported to the app instead of being lost', async () => {
  const page = {};
  const env = kindleEnv({ fetchJson: async () => { throw new Error('HTTP 401'); } });
  assert.equal(await hondanaCollectForDesktop(page, env, HONDANA_KINDLE_SPEC), 'failed');
  assert.deepEqual(JSON.parse(hondanaDesktopProbe(page)), { state: 'failed', message: '取り込めませんでした: HTTP 401' });
});

test('an empty kobo library is delivered as empty, with no clipboard diagnosis', async () => {
  const page = {};
  const env = {
    hostname: 'books.rakuten.co.jp',
    pathname: '/e-book/kobo/library/',
    fetchJson: async () => ({ result: { items: [], meta: { endNum: 0, sumCount: 0 } } }),
    copy: async () => assert.fail('must not copy'),
  };
  assert.equal(await hondanaCollectForDesktop(page, env, HONDANA_KOBO_SPEC), 'done');
  assert.deepEqual(JSON.parse(JSON.parse(hondanaDesktopProbe(page)).payload).items, []);
});

test('an honto page with no book rows is reported instead of emptying the honto shelf', async () => {
  const { JSDOM } = require('jsdom');
  const { HONDANA_HONTO_SPEC } = require('./honto.js');
  const page = {};
  const notice = new JSDOM('<!DOCTYPE html><p>お知らせ</p>').window.document;
  const env = { hostname: 'honto.jp', pathname: '/my.html', fetchPage: async () => ({ path: '/my/shelf.html', document: notice }) };
  assert.equal(await hondanaCollectForDesktop(page, env, HONDANA_HONTO_SPEC), 'failed');
  const probe = JSON.parse(hondanaDesktopProbe(page));
  assert.equal(probe.state, 'failed');
  assert.match(probe.message, /ログイン/);
});

test('a store that asks to sign in again is reported as such, not as a failure', async () => {
  const page = {};
  const spec = { isLibraryPage: () => true, collect: async () => ({ loginNeeded: true }) };
  assert.equal(await hondanaCollectForDesktop(page, {}, spec), 'login');
  assert.equal(JSON.parse(hondanaDesktopProbe(page)).state, 'login');
});
