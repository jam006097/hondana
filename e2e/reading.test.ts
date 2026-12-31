import assert from 'node:assert/strict';
import test from 'node:test';
import { book, listOf, ONE_KINDLE_BOOK, TWO_KINDLE_BOOKS } from './books.ts';
import { openApp, refusing } from './harness.ts';

const COLLECT = 'button.store-collect';
const LOGIN = 'button.store-login';
const ONE_KOBO_BOOK = listOf('kobo', [book('abc', 'Koboの本')]);

test('offers a login and a read button per store', async () => {
  const app = await openApp();
  assert.deepEqual(app.texts(LOGIN), [
    'Kindleにログイン',
    '楽天Koboにログイン',
    'hontoにログイン',
  ]);
  assert.deepEqual(app.texts(COLLECT), [
    'Kindleから読み込む',
    '楽天Koboから読み込む',
    'hontoから読み込む',
  ]);
});

test('reading is the main action, login the secondary one', async () => {
  const app = await openApp();
  assert.ok(app.all(COLLECT).every((button) => button.matches('.primary')));
  assert.ok(app.all(LOGIN).every((button) => button.matches('.secondary')));
});

test('the login button opens that store in its own window', async () => {
  const app = await openApp();
  await app.click(`${LOGIN}[data-store="kobo"]`);
  assert.deepEqual(
    app.fake.calls.map(({ command, args }) => [command, args?.['store']]),
    [['open_store_window', 'kobo']],
  );
  assert.equal(
    app.text('.notice'),
    '開いた窓で楽天Koboにログインし、本棚が出たら「楽天Koboから読み込む」を押してください',
  );
});

test('the read button puts the list on the shelf', async () => {
  const replies = { collect_from_store: ONE_KINDLE_BOOK };
  const app = await openApp({ replies });
  await app.read('kindle');
  assert.deepEqual(app.fake.calls, [
    { command: 'collect_from_store', args: { store: 'kindle' } },
  ]);
  assert.deepEqual(app.titles(), ['架空の本']);
  assert.equal(app.text('.notice'), 'Kindleから1冊を取り込みました');
});

test('a list that belongs to another store is refused', async () => {
  const app = await openApp();
  await app.collect('kindle', ONE_KOBO_BOOK);
  assert.equal(app.all('.book').length, 0);
  const refusal = '送り元のページとデータのストアが一致しません';
  assert.equal(app.text('.notice'), refusal);
});

test('errors are shown differently from good news', async () => {
  const app = await openApp();
  await app.collect('kobo', TWO_KINDLE_BOOKS);
  assert.ok(app.is('.notice', '.notice-error'));
  await app.collect('kindle', TWO_KINDLE_BOOKS);
  assert.ok(!app.is('.notice', '.notice-error'));
});

test('a refused read is told as it is and frees the button', async () => {
  const message = '先に「Kindleにログイン」で窓を開いてください';
  const replies = { collect_from_store: refusing(message) };
  const app = await openApp({ replies });
  await app.read('kindle');
  assert.equal(app.text('.notice'), message);
  assert.ok(app.is('.notice', '.notice-error'));
  assert.ok(!app.is(COLLECT, '[disabled]'));
});

test('a refusal to open the login window is told as it is', async () => {
  const message = '窓を開けませんでした: テスト';
  const replies = { open_store_window: refusing(message) };
  const app = await openApp({ replies });
  await app.click(`${LOGIN}[data-store="kindle"]`);
  assert.equal(app.text('.notice'), message);
});

test('while a store is read, nothing can be pressed again', async () => {
  const list = Promise.withResolvers<string>();
  const replies = { collect_from_store: () => list.promise };
  const app = await openApp({ replies });
  await app.read('kobo');
  const reading = '楽天Koboの本棚を読み込んでいます…';
  assert.equal(app.text('.notice'), reading);
  assert.equal(app.all(`${COLLECT}[disabled]`).length, 3);
  await app.read('kindle');
  assert.equal(app.callsOf('collect_from_store').length, 1);
  list.resolve(listOf('kobo', []));
  await app.pause();
  assert.equal(app.all(`${COLLECT}[disabled]`).length, 0);
  assert.equal(app.text('.notice'), '楽天Koboから0冊を取り込みました');
});

test('reading again replaces that store, keeps the other', async () => {
  const app = await openApp();
  await app.collect('kindle', ONE_KINDLE_BOOK);
  await app.collect('kobo', ONE_KOBO_BOOK);
  await app.collect('kindle', ONE_KINDLE_BOOK);
  assert.deepEqual(app.titles(), ['Koboの本', '架空の本']);
  assert.equal(app.text('.counts'), 'Kindle 1冊・楽天Kobo 1冊・表示 2冊');
});
