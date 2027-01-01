import assert from 'node:assert/strict';
import test from 'node:test';
import { book, kindleBook, listOf } from './books.ts';
import type { App } from './harness.ts';
import { openApp, reopened } from './harness.ts';

const ROW = '.arrivals';
const OLD = listOf('kindle', [kindleBook(1, '架空の本')]);
const WITH_NEW = listOf('kindle', [
  kindleBook(2, '架空の新刊'),
  kindleBook(1, '架空の本'),
]);
const WITH_MORE = listOf('kindle', [
  kindleBook(3, '架空の続刊'),
  kindleBook(2, '架空の新刊'),
  kindleBook(1, '架空の本'),
]);

async function signedOut(app: App, ...stores: string[]) {
  for (const store of stores) {
    await app.hear('store-login', `${store} login-page`);
  }
  return app;
}

async function kindleShelfThatGrows(...lists: string[]) {
  const first = await openApp();
  await first.collect('kindle', OLD);
  const answers = [...lists];
  const app = await reopened(first, {
    collect_from_store: () => answers.shift() ?? OLD,
  });
  return signedOut(app, 'kobo', 'honto');
}

const arrived = (app: App) => app.texts(`${ROW} .book .title`);

test('books a refresh brought in are shown above the shelf', async () => {
  const app = await kindleShelfThatGrows(WITH_NEW);
  app.nothingShown(ROW);
  await app.refreshList();
  assert.equal(app.text(`${ROW} .row-title`), '新しく入った本（1冊）');
  assert.deepEqual(arrived(app), ['架空の新刊']);
});

test('reading a store again shows its new books', async () => {
  const first = await openApp();
  await first.collect('kindle', OLD);
  await first.collect('kindle', WITH_NEW);
  assert.deepEqual(arrived(first), ['架空の新刊']);
});

test('the first reading of a store brings no new books row', async () => {
  const first = await openApp();
  await first.collect('kobo', listOf('kobo', [book('k1', '架空の漫画')]));
  const app = await reopened(first, {
    collect_from_store: ({ store }) =>
      store === 'kindle' ? OLD : listOf('kobo', [book('k1', '架空の漫画')]),
  });
  await app.hear('store-login', 'kindle library');
  await app.refreshList();
  assert.ok(app.titles().includes('架空の本'));
  app.nothingShown(ROW);
});

test('closing the row hides it until more books come', async () => {
  const app = await kindleShelfThatGrows(WITH_NEW, WITH_MORE);
  await app.refreshList();
  await app.click(`${ROW} .arrivals-close`);
  app.nothingShown(ROW);
  await app.refreshList();
  assert.deepEqual(arrived(app), ['架空の続刊']);
});

test('later arrivals come first, earlier ones stay', async () => {
  const app = await kindleShelfThatGrows(WITH_NEW, WITH_MORE);
  await app.refreshList();
  await app.refreshList();
  assert.deepEqual(arrived(app), ['架空の続刊', '架空の新刊']);
});

test('the row steps aside while searching or choosing a store', async () => {
  const app = await kindleShelfThatGrows(WITH_NEW);
  await app.refreshList();
  await app.input('input[type="search"]', '架空');
  app.nothingShown(ROW);
  await app.input('input[type="search"]', '');
  await app.click('.store-chip[data-store="kindle"]');
  app.nothingShown(ROW);
});

test('new books are not remembered after the app is closed', async () => {
  const app = await kindleShelfThatGrows(WITH_NEW);
  await app.refreshList();
  const again = await reopened(app);
  again.nothingShown(ROW);
});
