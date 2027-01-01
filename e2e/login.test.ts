import assert from 'node:assert/strict';
import test from 'node:test';
import type { StoreCode } from './books.ts';
import { book, listOf } from './books.ts';
import type { App } from './harness.ts';
import { openApp, reopened } from './harness.ts';

const LOGIN_EVENT = 'store-login';
const WAITED_ENOUGH_MS = 20_000;

const stateOf = (app: App, store: StoreCode) =>
  app.text(`.store-tile[data-store="${store}"] .login-state`);

const told = (app: App, payload: string) => app.hear(LOGIN_EVENT, payload);

test('every store says that its login is being checked', async () => {
  const app = await openApp();
  assert.deepEqual(app.texts('.login-state'), Array(3).fill('確認中…'));
});

test('each store shows whether it is logged in', async () => {
  const app = await openApp();
  await told(app, 'kindle library');
  await told(app, 'kobo login-page');
  assert.equal(stateOf(app, 'kindle'), 'ログイン済み');
  assert.equal(stateOf(app, 'kobo'), '未ログイン');
  assert.equal(stateOf(app, 'honto'), '確認中…');
  await told(app, 'kobo library');
  assert.equal(stateOf(app, 'kobo'), 'ログイン済み');
});

test('an unknown report changes nothing', async () => {
  const app = await openApp();
  await told(app, 'kindle something');
  assert.equal(stateOf(app, 'kindle'), '確認中…');
});

test('a store that does not answer says it cannot be checked', async () => {
  const app = await openApp();
  await told(app, 'kindle library');
  await app.pass(WAITED_ENOUGH_MS - 1);
  assert.equal(stateOf(app, 'honto'), '確認中…');
  await app.pass(1);
  assert.equal(stateOf(app, 'kindle'), 'ログイン済み');
  assert.equal(stateOf(app, 'honto'), '確認できません');
});

test('checking the logins reads no list of books', async () => {
  const app = await openApp();
  await app.prepareReaders();
  const asked = app.fake.calls.map(({ command, args }) => [
    command,
    args?.store,
  ]);
  const every = ['kindle', 'kobo', 'honto'];
  assert.deepEqual(
    asked,
    every.map((store) => ['check_login', store]),
  );
});

test('a store with a waiting reader is not opened twice', async () => {
  const first = await openApp();
  await first.collect('kobo', listOf('kobo', [book(1, '架空の本')]));
  const app = await reopened(first);
  await app.prepareReaders();
  const stores = app.callsOf('check_login').map(({ args }) => args?.store);
  assert.deepEqual(stores, ['kindle', 'honto']);
  assert.equal(app.callsOf('prepare_reader').length, 1);
});

test('the login button is named for what it does now', async () => {
  const app = await openApp();
  const button = 'button.store-login[data-store="kindle"]';
  assert.equal(app.text(button), 'Kindleにログイン');
  await told(app, 'kindle library');
  assert.equal(app.text(button), '公式ページを開く');
  await app.click(button);
  assert.equal(app.callsOf('open_store_window').length, 1);
  assert.equal(app.all('.toast').length, 0);
});
