const test = require('node:test');
const assert = require('node:assert/strict');
const { openApp, kindlePayload } = require('./harness.cjs');

const MANY = 1500;
const BUDGET_SHOW_MS = 6000;
const BUDGET_SEARCH_MS = 3000;

function manyBooks() {
  return kindlePayload(
    Array.from({ length: MANY }, (_, n) => ({
      asin: 'B' + String(n).padStart(9, '0'),
      title: `架空の本${n}`,
      authors: `作者${n % 50}`,
      productUrl: `https://m.media-amazon.com/${n}.jpg`,
    })),
  );
}

test(`${MANY}冊を並べる・探すのが遅くなっていない（jsdom での上限）`, async () => {
  const app = await openApp();
  await app.choose('select.grouping', 'none');
  const shownAt = performance.now();
  await app.post('https://read.amazon.co.jp', manyBooks());
  const showMs = performance.now() - shownAt;
  assert.equal(app.all('.book').length, MANY);
  const searchAt = performance.now();
  await app.input('input[type=search]', '架空の本149');
  const searchMs = performance.now() - searchAt;
  assert.equal(app.all('.book').length, 11);
  console.log(`並べる ${Math.round(showMs)}ms / 探す ${Math.round(searchMs)}ms`);
  assert.ok(showMs < BUDGET_SHOW_MS, `並べるのに ${showMs}ms`);
  assert.ok(searchMs < BUDGET_SEARCH_MS, `探すのに ${searchMs}ms`);
});

test('covers are fetched lazily and decoded off the main thread', async () => {
  const app = await openApp();
  await app.post('https://read.amazon.co.jp', manyBooks());
  const cover = app.doc.querySelector('img.cover');
  assert.equal(cover.getAttribute('loading'), 'lazy');
  assert.equal(cover.getAttribute('decoding'), 'async');
});
