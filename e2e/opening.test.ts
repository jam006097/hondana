import assert from 'node:assert/strict';
import test from 'node:test';
import type { StoreCode } from './books.ts';
import { book, listOf, ONE_KINDLE_BOOK } from './books.ts';
import type { Replies } from './fake-window.ts';
import { openApp, refusing, reopened } from './harness.ts';

const LINK = '.shelf .book .links a';
const KINDLE_READER = 'https://read.amazon.co.jp/?asin=B000000001';
const KOBO_BOOK = listOf('kobo', [book('abc123', '架空の漫画')]);
const HONTO_BOOKS = listOf('honto', [
  book(11111111, 'あ・先の本'),
  book(22222222, 'い・後の本'),
]);

async function shelfOf(store: StoreCode, list: string, replies: Replies = {}) {
  const app = await openApp({ replies });
  await app.collect(store, list);
  return app;
}

test('a Kindle book opens in the reader window of the app', async () => {
  const app = await shelfOf('kindle', ONE_KINDLE_BOOK);
  const { MouseEvent } = app.fake.window;
  const click = new MouseEvent('click', { bubbles: true, cancelable: true });
  app.one(LINK).dispatchEvent(click);
  await app.settle();
  assert.equal(click.defaultPrevented, true);
  assert.deepEqual(app.fake.calls, [
    { command: 'open_kindle_book', args: { url: KINDLE_READER } },
  ]);
});

test('without a reader window, Kindle opens in the browser', async () => {
  const replies = { open_kindle_book: refusing('だめ') };
  const app = await shelfOf('kindle', ONE_KINDLE_BOOK, replies);
  await app.click(LINK);
  const args = { url: KINDLE_READER };
  assert.deepEqual(app.fake.calls, [
    { command: 'open_kindle_book', args },
    { command: 'open_store_page', args },
  ]);
  assert.equal(app.all('.opening').length, 0);
});

test('a Kobo book opens once, and says it is opening', async () => {
  const opened = Promise.withResolvers<null>();
  const replies = { open_in_reader: () => opened.promise };
  const app = await shelfOf('kobo', KOBO_BOOK, replies);
  await app.click('.book a.open-cover');
  await app.click(LINK);
  assert.deepEqual(app.fake.calls, [
    { command: 'open_in_reader', args: { store: 'kobo', id: 'abc123' } },
  ]);
  assert.match(app.text('.opening .notice'), /楽天Koboで本を開いて/);
  assert.equal(app.all('.opening .spinner').length, 1);
  opened.resolve(null);
  await app.settle();
  assert.equal(app.all('.opening').length, 0);
});

test('a Kobo book that cannot be read says so', async () => {
  const message = 'この本はブラウザでは読めません';
  const replies = { open_in_reader: refusing(message) };
  const app = await shelfOf('kobo', KOBO_BOOK, replies);
  await app.click(LINK);
  assert.ok(app.text('.opening').includes(message));
  assert.ok(app.is('.opening', '.failed'));
  await app.click('.opening button');
  assert.equal(app.all('.opening').length, 0);
});

test('an opened honto book comes first, also next time', async () => {
  const app = await shelfOf('honto', HONTO_BOOKS);
  assert.deepEqual(app.titles(), ['あ・先の本', 'い・後の本']);
  app.all(LINK)[1]?.click();
  await app.settle();
  assert.deepEqual(app.fake.calls, [
    { command: 'open_in_reader', args: { store: 'honto', id: '22222222' } },
  ]);
  const opened = ['い・後の本', 'あ・先の本'];
  assert.deepEqual(app.titles(), opened);
  assert.deepEqual((await reopened(app)).titles(), opened);
});

test('a book that did not open keeps its place', async () => {
  const replies = { open_in_reader: refusing('だめ') };
  const app = await shelfOf('honto', HONTO_BOOKS, replies);
  await app.openTitled('い・後の本');
  assert.deepEqual(app.titles(), ['あ・先の本', 'い・後の本']);
  assert.equal(app.text('.opening .notice'), 'だめ');
});

for (const [store, list, prepared] of [
  ['kindle', ONE_KINDLE_BOOK, []],
  ['kobo', KOBO_BOOK, ['kobo']],
  ['honto', HONTO_BOOKS, ['honto']],
] as const) {
  test(`${store}: only readers that need it are prepared`, async () => {
    const app = await reopened(await shelfOf(store, list));
    await app.prepareReaders();
    const calls = app.callsOf('prepare_reader');
    const stores = calls.map((call) => call.args?.store);
    assert.deepEqual(stores, prepared);
  });
}
