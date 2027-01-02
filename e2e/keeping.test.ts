import assert from 'node:assert/strict';
import test from 'node:test';
import { kindleBook, listOf, TWO_KINDLE_BOOKS } from './books.ts';
import type { App } from './harness.ts';
import { LIBRARY_KEY, openApp, PERSIST_KEY, reopened } from './harness.ts';

const KEPT =
  'Kindleの一覧から本を読み取れなかったので、本棚のKindleの本はそのままです';
const READ = 'button.store-collect[data-store="kindle"]';

async function twoKindleBooks(): Promise<App> {
  const app = await openApp();
  await app.collect('kindle', TWO_KINDLE_BOOKS);
  return app;
}

test('an empty list keeps the books of that store and says so', async () => {
  const app = await twoKindleBooks();
  await app.collect('kindle', listOf('kindle', []));
  assert.equal(app.titles().length, 2);
  assert.equal(app.text('.notice'), KEPT);
  assert.equal((await reopened(app)).titles().length, 2);
});

test('a list with no readable book keeps the books too', async () => {
  const app = await twoKindleBooks();
  await app.collect('kindle', listOf('kindle', [{ asin: '' }, { no: 1 }]));
  assert.equal(app.titles().length, 2);
  assert.equal(app.text('.notice'), `${KEPT}（読めなかった2件）`);
});

test('a list with one readable book still replaces the store', async () => {
  const app = await twoKindleBooks();
  await app.collect('kindle', listOf('kindle', [kindleBook(3, '架空の三')]));
  assert.deepEqual(app.titles(), ['架空の三']);
});

test('a list read after the shelf was emptied is not put back', async () => {
  const app = await twoKindleBooks();
  const answer = Promise.withResolvers<string>();
  app.fake.replies['collect_from_store'] = () => answer.promise;
  await app.click(READ);
  await app.click('button.danger');
  await app.click('button.danger');
  answer.resolve(TWO_KINDLE_BOOKS);
  await app.settle();
  assert.equal(app.titles().length, 0);
  assert.doesNotMatch(app.saved() ?? '', /B00000000/);
  assert.equal(
    app.text('.notice'),
    '本棚を空にしたので、読み込んだKindleの一覧は入れませんでした',
  );
});

test('a broken saved shelf is told and kept aside', async () => {
  const storage = { [PERSIST_KEY]: '1', [LIBRARY_KEY]: '{broken' };
  const app = await openApp({ storage });
  assert.equal(app.all('.book').length, 0);
  assert.match(app.text('.notice'), /前に保存した本棚を読めませんでした/);
  assert.equal(app.saved('hondana.library.unreadable'), '{broken');
  await app.collect('kindle', TWO_KINDLE_BOOKS);
  assert.equal(app.saved('hondana.library.unreadable'), '{broken');
  assert.equal((await reopened(app)).titles().length, 2);
});

test('turning saving off also forgets a kept-aside broken shelf', async () => {
  const storage = { [PERSIST_KEY]: '1', [LIBRARY_KEY]: '{broken' };
  const app = await openApp({ storage });
  await app.check('input.persist', false);
  assert.equal(app.saved('hondana.library.unreadable'), null);
});
