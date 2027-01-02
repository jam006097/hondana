import assert from 'node:assert/strict';
import test from 'node:test';
import { listOf } from './books.ts';
import { openApp, PERSIST_KEY, VIEW_KEY } from './harness.ts';

const MANY = 1500;
const BUDGET_SHOW_MS = 6000;
const BUDGET_SEARCH_MS = 3000;

const MANY_BOOKS = listOf(
  'kindle',
  Array.from({ length: MANY }, (_, n) => ({
    asin: `B${String(n).padStart(9, '0')}`,
    title: `架空の本${String(n)}`,
    authors: `作者${String(n % 50)}`,
    productUrl: `https://m.media-amazon.com/${String(n)}.jpg`,
  })),
);

async function millisecondsOf(work: () => Promise<void>): Promise<number> {
  const from = performance.now();
  await work();
  return Math.round(performance.now() - from);
}

test('listing and searching 1500 books stays fast', async () => {
  const storage = { [PERSIST_KEY]: '1', [VIEW_KEY]: 'none,recent' };
  const app = await openApp({ storage });
  const show = await millisecondsOf(() => app.collect('kindle', MANY_BOOKS));
  assert.equal(app.all('.book').length, MANY);
  const search = await millisecondsOf(() =>
    app.input('input[type=search]', '架空の本149'),
  );
  assert.equal(app.all('.book').length, 11);
  console.log(`並べる ${String(show)}ms / 探す ${String(search)}ms`);
  assert.ok(show < BUDGET_SHOW_MS, `並べるのに ${String(show)}ms`);
  assert.ok(search < BUDGET_SEARCH_MS, `探すのに ${String(search)}ms`);
});

test('covers load lazily and decode off the main thread', async () => {
  const app = await openApp();
  await app.collect('kindle', MANY_BOOKS);
  assert.equal(app.attribute('img.cover', 'loading'), 'lazy');
  assert.equal(app.attribute('img.cover', 'decoding'), 'async');
});
