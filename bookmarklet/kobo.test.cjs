const test = require('node:test');
const assert = require('node:assert/strict');
const { hondanaRunKobo, hondanaCollectKobo, hondanaShape } = require('./kobo.js');

const LIBRARY_PATH = '/e-book/kobo/library/';

function page(items, endNum, sumCount) {
  return { result: { items, meta: { endNum, sumCount } } };
}

const firstPage = page(
  [
    { productId: 'a1b2c3', title: '架空の本 第1巻', contributors: '山田 太郎／佐藤 花子', imageUrl: 'https://tshop.r10s.jp/x.jpg', isbn: 'ignored' },
    { productId: 'd4e5f6', title: '架空の本 第2巻', contributors: '山田 太郎' },
  ],
  2,
  3,
);
const secondPage = page([{ productId: 'g7h8i9', title: '別の架空の本' }], 3, 3);

function fakeEnv(overrides) {
  const calls = { fetched: [], posted: [], alerts: [], copied: [], opened: [] };
  const env = {
    hostname: 'books.rakuten.co.jp',
    pathname: LIBRARY_PATH,
    fetchJson: async (path) => {
      calls.fetched.push(path);
      return path.includes('pn=2') ? secondPage : firstPage;
    },
    open: (url, name) => {
      calls.opened.push({ url, name });
      return { postMessage: (text, origin) => calls.posted.push({ text, origin }), close: () => calls.opened.push('closed') };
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

test('reads every page of the library list until the last item', async () => {
  const { env, calls } = fakeEnv();
  const payload = await hondanaCollectKobo(env);
  assert.equal(calls.fetched.length, 2);
  assert.match(calls.fetched[0], /^\/e-book\/kobo\/library\/web-api\?/);
  assert.match(calls.fetched[0], /pn=1/);
  assert.match(calls.fetched[0], /pc=100/);
  assert.deepEqual(payload.items.map((i) => i.id), ['a1b2c3', 'd4e5f6', 'g7h8i9']);
});

test('keeps only what the shelf shows and no sales page link', async () => {
  const { env } = fakeEnv();
  const [first] = (await hondanaCollectKobo(env)).items;
  assert.deepEqual(first, {
    id: 'a1b2c3',
    title: '架空の本 第1巻',
    authors: '山田 太郎／佐藤 花子',
    coverUrl: 'https://tshop.r10s.jp/x.jpg',
  });
});

test('stops when the list has no items', async () => {
  const { env, calls } = fakeEnv({
    fetchJson: async (path) => {
      calls.fetched.push(path);
      return { result: { items: null, meta: { endNum: 0, sumCount: 0 } } };
    },
  });
  const payload = await hondanaCollectKobo(env);
  assert.equal(payload.items.length, 0);
  assert.equal(calls.fetched.length, 1);
});

test('sends the payload to the app tab', async () => {
  const { env, calls } = fakeEnv();
  assert.equal(await hondanaRunKobo('https://hondana.example', env), 'sent');
  assert.equal(JSON.parse(calls.posted[0].text).store, 'kobo');
});

test('does nothing outside the Kobo library page', async () => {
  const { env, calls } = fakeEnv({ pathname: '/rk/a1b2c3/' });
  assert.equal(await hondanaRunKobo('https://hondana.example', env), 'wrong-page');
  assert.equal(calls.fetched.length, 0);
});

test('when nothing is found, closes the app tab and copies only the shape of the reply', async () => {
  const odd = { data: { list: [{ name: '秘密の書名', code: 'zz9' }] }, total: 1 };
  const { env, calls } = fakeEnv({ fetchJson: async () => odd });
  assert.equal(await hondanaRunKobo('https://hondana.example', env), 'diagnosed');
  assert.ok(calls.opened.includes('closed'));
  assert.equal(calls.posted.length, 0);
  assert.deepEqual(JSON.parse(calls.copied[0]), { kind: 'hondana-kobo-shape', shape: { data: { list: [{ name: 'string', code: 'string' }] }, total: 'number' } });
});

test('shape keeps keys and types but never values', () => {
  assert.deepEqual(hondanaShape({ a: [1, 2], b: null, c: { d: true, e: 'secret' } }), { a: ['number'], b: 'null', c: { d: 'boolean', e: 'string' } });
});

test('asks for the most recently updated books first and says the list is in that order', async () => {
  const { env, calls } = fakeEnv();
  const payload = await hondanaCollectKobo(env);
  assert.ok(calls.fetched.every((path) => new URLSearchParams(path.split('?')[1]).get('sort') === '2'));
  assert.equal(payload.order, 'recent');
});
