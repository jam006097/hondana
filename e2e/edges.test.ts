import assert from 'node:assert/strict';
import test from 'node:test';
import { book, kindleBook, listOf, TWO_KINDLE_BOOKS } from './books.ts';
import type { App } from './harness.ts';
import { openApp } from './harness.ts';

const CLEAR = 'button.danger';
const SERIES = listOf('kindle', [
  kindleBook(1, '架空の旅（１）'),
  kindleBook(2, '架空の旅（２）'),
  kindleBook(3, '別の本'),
]);
const ONE_KOBO = listOf('kobo', [book('k1', '架空の漫画')]);

async function clearShelf(app: App) {
  await app.click(CLEAR);
  await app.click(CLEAR);
}

test('a store chosen before emptying hides no later books', async () => {
  const app = await openApp();
  await app.collect('kindle', TWO_KINDLE_BOOKS);
  await app.collect('kobo', ONE_KOBO);
  await app.click('.store-chip[data-store="kobo"]');
  assert.equal(app.titles().length, 1);
  await clearShelf(app);
  await app.collect('kindle', TWO_KINDLE_BOOKS);
  assert.equal(app.titles().length, 2);
});

test('an open series closes when the shelf is emptied', async () => {
  const app = await openApp();
  await app.collect('kindle', SERIES);
  await app.click('.bundle-open');
  assert.equal(app.all('.series').length, 1);
  await clearShelf(app);
  await app.collect('kindle', SERIES);
  assert.equal(app.all('.series').length, 0);
});

test('a search typed before emptying stays in sight', async () => {
  const app = await openApp();
  await app.collect('kindle', SERIES);
  await app.input('input[type=search]', '別の');
  await clearShelf(app);
  await app.collect('kindle', SERIES);
  assert.equal(app.value('input[type=search]'), '別の');
  assert.deepEqual(app.titles(), ['別の本']);
});
