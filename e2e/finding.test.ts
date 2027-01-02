import assert from 'node:assert/strict';
import test from 'node:test';
import { kindleBook, listOf } from './books.ts';
import { openApp } from './harness.ts';

type App = Awaited<ReturnType<typeof openApp>>;

const SEARCH = 'input[type=search]';
const GAPS = 'button.gaps-toggle';
const trip = (n: number) =>
  kindleBook(n, `架空の旅（${String(n)}）`, { authors: ['山田 太郎'] });
const BOOKS = listOf('kindle', [
  trip(1),
  trip(2),
  trip(5),
  kindleBook(6, '架空の海（1）', { authors: ['佐藤'] }),
  kindleBook(7, '架空の海（2）', { authors: ['佐藤'] }),
  kindleBook(8, 'タビの話', { authors: ['スズキ'] }),
]);

async function shelf(): Promise<App> {
  const app = await openApp();
  await app.collect('kindle', BOOKS);
  return app;
}

test('a search of two words finds books by author and title', async () => {
  const app = await shelf();
  await app.input(SEARCH, '山田　５');
  assert.deepEqual(app.titles(), ['架空の旅（5）']);
});

test('a search in hiragana finds a title in katakana', async () => {
  const app = await shelf();
  await app.input(SEARCH, 'たび すずき');
  assert.deepEqual(app.titles(), ['タビの話']);
});

test('series with missing volumes can be shown alone', async () => {
  const app = await shelf();
  assert.equal(app.text(GAPS), '抜けている巻があるシリーズ（1）');
  assert.equal(app.attribute(GAPS, 'aria-pressed'), 'false');
  await app.click(GAPS);
  assert.deepEqual(app.texts('.shelf-panel .bundle .bundle-name'), [
    '架空の旅',
  ]);
  assert.deepEqual(app.titles(), []);
  await app.click(GAPS);
  assert.equal(app.all('.shelf-panel .bundle').length, 2);
});

test('the gaps button is offered only when a series has gaps', async () => {
  const app = await openApp();
  await app.collect('kindle', listOf('kindle', [trip(1), trip(2)]));
  app.nothingShown(GAPS);
  await app.choose('select.grouping', 'none');
  app.nothingShown(GAPS);
});

test('leaving series grouping shows every book again', async () => {
  const app = await shelf();
  await app.click(GAPS);
  await app.choose('select.grouping', 'none');
  assert.equal(app.titles().length, 6);
});
