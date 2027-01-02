import assert from 'node:assert/strict';
import test from 'node:test';
import { TWO_KINDLE_BOOKS } from './books.ts';
import { openApp } from './harness.ts';

type App = Awaited<ReturnType<typeof openApp>>;

function sections(app: App): string[] {
  return app
    .all('main > section.card')
    .map((section) => section.classList[1] ?? '');
}

test('with no books the stores come first and shelf tools wait', async () => {
  const app = await openApp();
  assert.deepEqual(sections(app), ['import', 'shelf-panel', 'settings']);
  app.nothingShown('.shelf-panel .toolbar');
});

test('with books the shelf comes first and the stores follow', async () => {
  const app = await openApp();
  await app.collect('kindle', TWO_KINDLE_BOOKS);
  assert.deepEqual(sections(app), ['shelf-panel', 'import', 'settings']);
  assert.equal(app.all('.shelf-panel .toolbar').length, 1);
});

test('the stores below the shelf still read a store', async () => {
  const app = await openApp();
  await app.collect('kindle', TWO_KINDLE_BOOKS);
  await app.collect('kindle', TWO_KINDLE_BOOKS);
  assert.equal(app.titles().length, 2);
});
