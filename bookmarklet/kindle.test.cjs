const test = require('node:test');
const assert = require('node:assert/strict');
const { hondanaCollectKindle, HONDANA_KINDLE_SPEC } = require('./kindle.js');

function fakeEnv(overrides) {
  const calls = { fetched: [] };
  const env = {
    hostname: 'read.amazon.co.jp',
    fetchJson: async (path) => {
      calls.fetched.push(path);
      return path.includes('paginationToken=t2')
        ? { itemsList: [{ asin: 'B000000002', title: '二冊目', authors: 'B', extra: 'x' }] }
        : { itemsList: [{ asin: 'B000000001', title: '一冊目', authors: 'A', percentageRead: 10, webReaderUrl: 'https://read.amazon.co.jp/?asin=B000000001' }], paginationToken: 't2' };
    },
    ...overrides,
  };
  return { env, calls };
}

test('collects every page into one list with only what the shelf shows', async () => {
  const { env, calls } = fakeEnv();
  const payload = await hondanaCollectKindle(env);
  assert.equal(calls.fetched.length, 2);
  assert.equal(payload.format, 'hondana-import');
  assert.equal(payload.store, 'kindle');
  assert.deepEqual(payload.items.map((i) => i.title), ['一冊目', '二冊目']);
  assert.equal('extra' in payload.items[1], false);
  assert.equal(payload.items[0].readerUrl, 'https://read.amazon.co.jp/?asin=B000000001');
});

test('works only on the Kindle library host', () => {
  assert.equal(HONDANA_KINDLE_SPEC.isLibraryPage({ hostname: 'read.amazon.co.jp' }), true);
  assert.equal(HONDANA_KINDLE_SPEC.isLibraryPage({ hostname: 'www.amazon.co.jp' }), false);
});

test('a failed request is passed on to the caller', async () => {
  const { env } = fakeEnv({
    fetchJson: async () => {
      throw new Error('HTTP 403');
    },
  });
  await assert.rejects(hondanaCollectKindle(env), /HTTP 403/);
});

test('asks for the most recently opened books first and says the list is in that order', async () => {
  const { env, calls } = fakeEnv();
  const payload = await hondanaCollectKindle(env);
  assert.ok(calls.fetched.every((path) => new URLSearchParams(path.split('?')[1]).get('sortType') === 'recency'));
  assert.equal(payload.order, 'recent');
});

test('never carries order or account details that the store page also sends', async () => {
  const { env } = fakeEnv({
    fetchJson: async () => ({
      itemsList: [{ asin: 'B000000003', title: '架空の本', authors: 'A', orderId: 'D01-0000000', purchaseDate: '2026-01-01', customerEmail: 'someone@example.com' }],
    }),
  });
  const payload = await hondanaCollectKindle(env);
  assert.deepEqual(Object.keys(payload.items[0]).sort(), ['asin', 'authors', 'percentageRead', 'productUrl', 'readerUrl', 'sample', 'title']);
  assert.doesNotMatch(JSON.stringify(payload), /D01-0000000|2026-01-01|someone@example\.com/);
});

test('a sample is marked and a bought book is not', async () => {
  const { env } = fakeEnv({
    fetchJson: async () => ({
      itemsList: [
        { asin: 'B000000001', title: '買った本', resourceType: 'EBOOK', originType: 'PURCHASE' },
        { asin: 'B000000002', title: '見本', resourceType: 'EBOOK_SAMPLE' },
        { asin: 'B000000003', title: '印の無い本' },
      ],
    }),
  });
  assert.deepEqual((await hondanaCollectKindle(env)).items.map((i) => i.sample), [false, true, false]);
});
