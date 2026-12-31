const test = require('node:test');
const assert = require('node:assert/strict');
const { hondanaCollectKobo, HONDANA_KOBO_SPEC } = require('./kobo.js');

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
  const calls = { fetched: [] };
  const env = {
    hostname: 'books.rakuten.co.jp',
    pathname: LIBRARY_PATH,
    fetchJson: async (path) => {
      calls.fetched.push(path);
      return path.includes('pn=2') ? secondPage : firstPage;
    },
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
    sample: false,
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

test('asks for the most recently viewed books first and says the list is in that order', async () => {
  const { env, calls } = fakeEnv();
  const payload = await hondanaCollectKobo(env);
  assert.ok(calls.fetched.every((path) => new URLSearchParams(path.split('?')[1]).get('sort') === '2'));
  assert.equal(payload.order, 'recent');
});

test('works only on the Kobo library page', () => {
  assert.equal(HONDANA_KOBO_SPEC.isLibraryPage({ hostname: 'books.rakuten.co.jp', pathname: LIBRARY_PATH }), true);
  assert.equal(HONDANA_KOBO_SPEC.isLibraryPage({ hostname: 'books.rakuten.co.jp', pathname: '/rk/a1b2c3/' }), false);
});

test('reads bought books and previews in one list and marks the previews', async () => {
  const { env, calls } = fakeEnv({
    fetchJson: async (path) => {
      calls.fetched.push(path);
      return page([{ productId: 'a', title: '買った本', previewFlg: '0' }, { productId: 'b', title: '見本', previewFlg: '1' }, { productId: 'c', title: '見本2', previewFlg: 1 }], 3, 3);
    },
  });
  const payload = await hondanaCollectKobo(env);
  assert.equal(new URLSearchParams(calls.fetched[0].split('?')[1]).get('pv'), '0');
  assert.deepEqual(payload.items.map((i) => i.sample), [false, true, true]);
});
