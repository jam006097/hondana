import assert from 'node:assert/strict';
import test from 'node:test';
import { ONE_KINDLE_BOOK, TWO_KINDLE_BOOKS } from './books.ts';
import type { App } from './harness.ts';
import { LIBRARY_KEY, openApp, PERSIST_KEY, reopened } from './harness.ts';

const SAVING = 'input.persist';
const READER = 'https://read.amazon.co.jp/';
const EVIL = 'https://evil.example/';

async function appWithTwoBooks() {
  const app = await openApp();
  await app.collect('kindle', TWO_KINDLE_BOOKS);
  return app;
}

const openWithSaved = (library: string) =>
  openApp({ storage: { [PERSIST_KEY]: '1', [LIBRARY_KEY]: library } });

test('the shelf is kept on this computer by default', async () => {
  const first = await openApp();
  assert.ok(first.is(SAVING, ':checked'));
  await first.collect('kindle', ONE_KINDLE_BOOK);
  assert.match(first.saved() ?? '', /B000000001/);
  assert.deepEqual((await reopened(first)).titles(), ['架空の本']);
});

test('restores the shelf after saving was switched on', async () => {
  const first = await appWithTwoBooks();
  await first.check(SAVING, false);
  assert.equal(first.saved(), null);
  await first.check(SAVING, true);
  assert.equal(first.saved(PERSIST_KEY), '1');
  const second = await reopened(first);
  assert.equal(second.all('.book').length, 2);
  assert.ok(second.is(SAVING, ':checked'));
});

test('turning saving off deletes the shelf and stays off', async () => {
  const first = await appWithTwoBooks();
  await first.check(SAVING, false);
  assert.equal(first.saved(), null);
  assert.equal(first.saved(PERSIST_KEY), '0');
  const second = await reopened(first);
  assert.ok(!second.is(SAVING, ':checked'));
  assert.equal(second.all('.book').length, 0);
});

test('the saving switch says what happened', async () => {
  const app = await appWithTwoBooks();
  await app.check(SAVING, false);
  assert.equal(app.text('.notice'), 'このパソコンの保存データを消しました');
  await app.check(SAVING, true);
  assert.equal(app.text('.notice'), 'このパソコンに保存します');
});

test('the saving switch says where the shelf lives', async () => {
  const app = await openApp();
  assert.match(app.text(`label:has(${SAVING})`), /このパソコンに保存/);
});

test('clears the shelf only when pressed twice', async () => {
  const app = await appWithTwoBooks();
  await app.click('button.danger');
  assert.equal(app.all('.book').length, 2);
  assert.equal(app.text('button.danger'), 'もう一度押すと空にします');
  await app.click('button.danger');
  assert.equal(app.all('.book').length, 0);
  assert.equal(app.text('.notice'), '本棚を空にしました');
  assert.equal(app.text('button.danger'), '本棚を空にする');
});

test('clearing the shelf also clears the saved copy', async () => {
  const first = await appWithTwoBooks();
  assert.equal((await reopened(first)).all('.book').length, 2);
  await first.click('button.danger');
  await first.click('button.danger');
  assert.equal((await reopened(first)).all('.book').length, 0);
});

test('reading again after clearing brings the books back', async () => {
  const app = await appWithTwoBooks();
  await app.click('button.danger');
  await app.click('button.danger');
  await app.collect('kindle', TWO_KINDLE_BOOKS);
  assert.equal(app.all('.book').length, 2);
});

test('a saved shelf changed to point elsewhere is not shown', async () => {
  const original = (await appWithTwoBooks()).saved() ?? '';
  const untouched = await openWithSaved(original);
  assert.equal(untouched.all('.book').length, 2);
  const changed = original.replaceAll(READER, EVIL);
  assert.notEqual(changed, original);
  const second = await openWithSaved(changed);
  assert.equal(second.all('.book').length, 0);
  assert.equal(second.all(`a[href^="${EVIL}"]`).length, 0);
});

test('a broken saved shelf starts empty instead of failing', async () => {
  const app = await openWithSaved('{broken');
  assert.equal(app.text('h1'), '電子書籍まとめ本棚');
  assert.equal(app.all('.book').length, 0);
});

test('a shelf of an older version opens the reader, not the shop', async () => {
  const holding = {
    store: 'kindle',
    item_id: 'B000000001',
    title: '架空の本',
    authors: [],
    cover_url: null,
    percent_read: null,
    open_url: 'https://www.amazon.co.jp/dp/B000000001',
  };
  const saved = JSON.stringify({ version: 1, holdings: [holding] });
  const app = await openWithSaved(saved);
  const links = app.attributes('.book .links a', 'href');
  assert.deepEqual(links, [`${READER}?asin=B000000001`]);
});

function fillTheDisk({ fake }: App) {
  fake.window.Storage.prototype.setItem = () => {
    throw new Error('full');
  };
}

const NOT_SAVED = /保存できませんでした/;

test('a shelf that cannot be saved says so and is still shown', async () => {
  const app = await openApp();
  fillTheDisk(app);
  await app.collect('kindle', ONE_KINDLE_BOOK);
  assert.match(app.text('.toast.failed .notice'), NOT_SAVED);
  assert.deepEqual(app.titles(), ['架空の本']);
});

test('saving that cannot be switched on says so and stays off', async () => {
  const app = await appWithTwoBooks();
  await app.check(SAVING, false);
  fillTheDisk(app);
  await app.check(SAVING, true);
  assert.match(app.text('.toast.failed .notice'), NOT_SAVED);
  assert.ok(!app.is(SAVING, ':checked'));
});

test('a book still opens when the order cannot be saved', async () => {
  const app = await appWithTwoBooks();
  fillTheDisk(app);
  await app.click('.book a');
  assert.equal(app.callsOf('open_kindle_book').length, 1);
  assert.equal(app.all('.toast.failed').length, 0);
});
