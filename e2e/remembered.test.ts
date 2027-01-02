import assert from 'node:assert/strict';
import test from 'node:test';
import { TWO_KINDLE_BOOKS, kindleBook, listOf } from './books.ts';
import {
  LIBRARY_KEY,
  PERSIST_KEY,
  VIEW_KEY,
  openApp,
  reopened,
} from './harness.ts';

const GROUPING = 'select.grouping';
const SORT = 'select.sort';

const SERIES = listOf('kindle', [
  kindleBook(1, '架空の旅（１）'),
  kindleBook(2, '架空の旅（２）'),
  kindleBook(3, '別の架空の本', { authors: ['佐藤'] }),
]);

test('the chosen grouping and order come back next time', async () => {
  const app = await openApp();
  await app.collect('kindle', SERIES);
  await app.choose(GROUPING, 'none');
  await app.choose(SORT, 'title');
  const again = await reopened(app);
  assert.equal(again.value(GROUPING), 'none');
  assert.equal(again.value(SORT), 'title');
  assert.equal(again.all('.bundle').length, 0);
  assert.deepEqual(again.titles(), [
    '別の架空の本',
    '架空の旅（１）',
    '架空の旅（２）',
  ]);
});

test('only the two choices are kept', async () => {
  const app = await openApp();
  await app.collect('kindle', SERIES);
  await app.input('input[type="search"]', '架空');
  await app.click('.store-chip[data-store="kindle"]');
  await app.choose(GROUPING, 'author');
  assert.equal(app.saved(VIEW_KEY), 'author,recent');
});

test('with saving off the choices are not kept', async () => {
  const app = await openApp();
  await app.collect('kindle', SERIES);
  await app.choose(SORT, 'author');
  await app.check('input.persist', false);
  assert.equal(app.saved(VIEW_KEY), null);
  await app.choose(GROUPING, 'none');
  assert.equal(app.saved(VIEW_KEY), null);
  const again = await reopened(app);
  await again.collect('kindle', SERIES);
  assert.equal(again.value(GROUPING), 'series');
});

test('a shelf saved by the previous version opens as before', async () => {
  const first = await openApp();
  await first.collect('kindle', TWO_KINDLE_BOOKS);
  const storage = {
    [LIBRARY_KEY]: first.saved() ?? '',
    [PERSIST_KEY]: '1',
  };
  const app = await openApp({ storage });
  assert.equal(app.value(GROUPING), 'series');
  assert.equal(app.value(SORT), 'recent');
  assert.equal(app.titles().length, 2);
});

test('broken choices still open the shelf with the first choices', async () => {
  const first = await openApp();
  await first.collect('kindle', TWO_KINDLE_BOOKS);
  for (const broken of ['%%%', '{"grouping":1}', 'none,']) {
    const storage = {
      [LIBRARY_KEY]: first.saved() ?? '',
      [VIEW_KEY]: broken,
    };
    const app = await openApp({ storage });
    assert.equal(app.titles().length, 2, broken);
    const expected = broken === 'none,' ? 'none' : 'series';
    assert.equal(app.value(GROUPING), expected, broken);
    assert.equal(app.value(SORT), 'recent', broken);
  }
});
