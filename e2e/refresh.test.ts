import assert from 'node:assert/strict';
import test from 'node:test';
import type { StoreCode } from './books.ts';
import {
  book,
  kindleBook,
  listOf,
  ONE_KINDLE_BOOK,
  recentListOf,
} from './books.ts';
import type { Handler } from './fake-window.ts';
import type { App } from './harness.ts';
import { openApp, PERSIST_KEY, refusing, reopened } from './harness.ts';

const ONE_DAY_MS = 86_400_000;
const REFRESH = 'button.refresh-list';
const ONE_KOBO_BOOK = listOf('kobo', [book('abc123', '架空の漫画')]);
const KINDLE_WITH_NEWS = listOf('kindle', [
  kindleBook(1, '架空の本'),
  kindleBook(9, '架空の新刊'),
]);
const KOBO_WITH_NEWS = listOf('kobo', [
  book('abc123', '架空の漫画'),
  book('new999', '架空の続き'),
]);
const NOTHING_NEW = '一覧を更新しました（Kindle 増減なし）';

const numbered = (...order: number[]) =>
  recentListOf(
    'kindle',
    order.map((n) => kindleBook(n, `本${String(n)}`)),
  );

async function signedOut(app: App, ...stores: StoreCode[]) {
  for (const store of stores) {
    await app.hear('store-login', `${store} login-page`);
  }
  return app;
}

async function kindleShelf(collect_from_store: string | Handler) {
  const first = await openApp();
  await first.collect('kindle', ONE_KINDLE_BOOK);
  const app = await reopened(first, { collect_from_store });
  return signedOut(app, 'kobo', 'honto');
}

async function twoStoreShelf(answer: (store: StoreCode) => unknown) {
  const first = await openApp();
  await first.collect('kindle', ONE_KINDLE_BOOK);
  await first.collect('kobo', ONE_KOBO_BOOK);
  const app = await reopened(first, {
    collect_from_store: ({ store }) => answer(store as StoreCode),
  });
  return signedOut(app, 'honto');
}

test('the app never reads the stores on its own', async () => {
  const app = await kindleShelf(ONE_KINDLE_BOOK);
  assert.equal(app.fake.clock.repeating(), 0);
  await app.pass(ONE_DAY_MS);
  assert.ok(app.fake.clock.ran > 0);
  assert.deepEqual(app.callsOf('collect_from_store'), []);
});

test('refreshing reads every store and says what changed', async () => {
  const app = await twoStoreShelf((store) =>
    store === 'kindle' ? KINDLE_WITH_NEWS : ONE_KOBO_BOOK,
  );
  assert.equal(app.text(REFRESH), '一覧を更新');
  await app.refreshList();
  assert.deepEqual(app.callsOf('collect_from_store'), [
    { command: 'collect_from_store', args: { store: 'kindle' } },
    { command: 'collect_from_store', args: { store: 'kobo' } },
  ]);
  const shown = ['架空の新刊', '架空の本', '架空の漫画'];
  assert.deepEqual(app.titles().sort(), shown.sort());
  const news = '一覧を更新しました（Kindle 新しく1冊、楽天Kobo 増減なし）';
  assert.equal(app.text('.notice'), news);
});

test('a store with no readable books keeps its books', async () => {
  const app = await twoStoreShelf((store) =>
    store === 'kindle' ? listOf('kindle', []) : KOBO_WITH_NEWS,
  );
  await app.refreshList();
  assert.equal(app.callsOf('collect_from_store').length, 2);
  const shown = ['架空の本', '架空の漫画', '架空の続き'];
  assert.deepEqual(app.titles().sort(), shown.sort());
  const notice = /楽天Kobo 新しく1冊.*Kindle.*そのまま/;
  assert.match(app.text('.notice'), notice);
});

test('a store whose reply changed shape is skipped by name', async () => {
  const changed = '取り込めませんでした: Kindleの返事を読めませんでした';
  const app = await twoStoreShelf((store) =>
    store === 'kindle' ? refusing(changed)() : KOBO_WITH_NEWS,
  );
  await app.refreshList();
  const shown = ['架空の本', '架空の漫画', '架空の続き'];
  assert.deepEqual(app.titles().sort(), shown.sort());
  assert.match(
    app.text('.notice'),
    /Kobo 新しく1冊.*Kindleは一覧から本を読み取/,
  );
});

test('the button rests while the stores are being read', async () => {
  const answer = Promise.withResolvers<string>();
  const app = await twoStoreShelf(() => answer.promise);
  await app.click(REFRESH);
  assert.ok(app.is(REFRESH, '[disabled]'));
  assert.equal(app.text('.notice'), 'Kindleの本棚を読み込んでいます…');
  await app.click(REFRESH);
  assert.equal(app.callsOf('collect_from_store').length, 1);
  answer.resolve(ONE_KINDLE_BOOK);
  await app.settle();
  assert.ok(!app.is(REFRESH, '[disabled]'));
});

test('an empty shelf offers no refresh button', async () => {
  assert.equal((await openApp()).all(REFRESH).length, 0);
});

test('a store that cannot be read says why', async () => {
  const reason = '開いた窓でKindleにログインしてください';
  const app = await kindleShelf(refusing(reason));
  await app.refreshList();
  const told = `一覧を更新できませんでした。Kindleは読めませんでした（${reason}）`;
  assert.equal(app.text('.notice'), told);
  assert.ok(app.is('.notice', '.notice-error'));
  assert.ok(!app.is(REFRESH, '[disabled]'));
  assert.deepEqual(app.titles(), ['架空の本']);
});

test('after logging in, pressing again refreshes the shelf', async () => {
  const app = await kindleShelf(refusing('ログインしてください'));
  await app.refreshList();
  assert.deepEqual(app.titles(), ['架空の本']);
  app.fake.replies['collect_from_store'] = KINDLE_WITH_NEWS;
  await app.refreshList();
  assert.deepEqual(app.titles().sort(), ['架空の新刊', '架空の本'].sort());
});

test('refreshing brings books read elsewhere to the front', async () => {
  const first = await openApp();
  await first.collect('kindle', numbered(1, 2));
  const again = await reopened(first, { collect_from_store: numbered(2, 1) });
  const app = await signedOut(again, 'kobo', 'honto');
  assert.deepEqual(app.titles(), ['本1', '本2']);
  await app.refreshList();
  assert.deepEqual(app.titles(), ['本2', '本1']);
  assert.equal(app.text('.notice'), NOTHING_NEW);
});

test('a refresh begun before opening does not undo it', async () => {
  const answer = Promise.withResolvers<string>();
  const list = numbered(1, 2, 3);
  const app = await signedOut(await openApp(), 'kobo', 'honto');
  await app.collect('kindle', list);
  app.fake.replies['collect_from_store'] = () => answer.promise;
  await app.click(REFRESH);
  await app.openTitled('本3');
  assert.deepEqual(app.titles(), ['本3', '本1', '本2']);
  answer.resolve(list);
  await app.settle();
  assert.equal(app.text('.notice'), NOTHING_NEW);
  assert.deepEqual(app.titles(), ['本3', '本1', '本2']);
});

const TRIP_AUTHORS = ['山田'];
const tripVolume = (n: number) =>
  kindleBook(n, `架空の旅（${String(n)}）`, { authors: TRIP_AUTHORS });
const TRIP_KOBO = listOf('kobo', [
  book('k3', '架空の旅（３）', { authors: '山田' }),
]);

async function tripShelfRefreshedWith(newer: string) {
  const first = await openApp();
  await first.collect('kindle', recentListOf('kindle', [tripVolume(1)]));
  await first.collect('kobo', TRIP_KOBO);
  const app = await reopened(first, {
    collect_from_store: ({ store }) => (store === 'kindle' ? newer : TRIP_KOBO),
  });
  await app.refreshList();
  return app;
}

test('a series opened after a refresh has the new Kindle volume', async () => {
  const newer = recentListOf('kindle', [tripVolume(2), tripVolume(1)]);
  const app = await tripShelfRefreshedWith(newer);
  assert.match(app.text('.notice'), /Kindle 新しく1冊、楽天Kobo 増減なし/);
  await app.click('.bundle-open');
  const inside = app.texts('.series .book .title').sort();
  const expected = ['架空の旅（1）', '架空の旅（2）', '架空の旅（３）'];
  assert.deepEqual(inside, expected.sort());
});

test('a series opened before Kindle answers fills in', async () => {
  const first = await openApp();
  const first2 = [tripVolume(1), tripVolume(3)];
  await first.collect('kindle', recentListOf('kindle', first2));
  const answer = Promise.withResolvers<string>();
  const app = await reopened(first, {
    collect_from_store: () => answer.promise,
  });
  await app.click(REFRESH);
  await app.click('.bundle-open');
  answer.resolve(recentListOf('kindle', [tripVolume(2), ...first2]));
  await app.settle();
  const inside = app.texts('.series .book .title').sort();
  assert.deepEqual(inside, ['架空の旅（1）', '架空の旅（2）', '架空の旅（3）']);
});

const LOGIN_EVENT = 'store-login';

async function koboOnlyShelf(answer: (store: StoreCode) => unknown) {
  const first = await openApp();
  await first.collect('kobo', TRIP_KOBO);
  return reopened(first, {
    collect_from_store: ({ store }) => answer(store as StoreCode),
  });
}

const KINDLE_TRIP = recentListOf('kindle', [tripVolume(1), tripVolume(2)]);

test('a signed-in store with no books on the shelf is read too', async () => {
  const app = await koboOnlyShelf((store) =>
    store === 'kindle' ? KINDLE_TRIP : TRIP_KOBO,
  );
  await app.hear(LOGIN_EVENT, 'kindle library');
  await app.refreshList();
  const asked = app.callsOf('collect_from_store').map((c) => c.args?.['store']);
  assert.deepEqual(asked, ['kindle', 'kobo']);
  assert.match(app.text('.notice'), /Kindle 新しく2冊、楽天Kobo 増減なし/);
  await app.click('.bundle-open');
  const inside = app.texts('.series .book .title').sort();
  const expected = ['架空の旅（1）', '架空の旅（2）', '架空の旅（３）'];
  assert.deepEqual(inside, expected.sort());
});

test('a store still being checked is skipped and named', async () => {
  const app = await koboOnlyShelf(() => TRIP_KOBO);
  await app.refreshList();
  const asked = app.callsOf('collect_from_store').map((c) => c.args?.['store']);
  assert.deepEqual(asked, ['kobo']);
  assert.match(app.text('.notice'), /Kindle・hontoはログインを確かめ/);
});

test('a signed-out store with no books is left out quietly', async () => {
  const app = await koboOnlyShelf(() => TRIP_KOBO);
  await app.hear(LOGIN_EVENT, 'kindle login-page');
  await app.hear(LOGIN_EVENT, 'honto login-page');
  await app.refreshList();
  assert.equal(app.text('.notice'), '一覧を更新しました（楽天Kobo 増減なし）');
});

test('a store that fails does not stop the others', async () => {
  const app = await twoStoreShelf((store) =>
    store === 'kindle' ? refusing('ログインしてください')() : ONE_KOBO_BOOK,
  );
  await app.refreshList();
  const asked = app.callsOf('collect_from_store').map((c) => c.args?.['store']);
  assert.deepEqual(asked, ['kindle', 'kobo']);
  const told =
    /楽天Kobo 増減なし.*Kindleは読めませんでした（ログインしてください）/;
  assert.match(app.text('.notice'), told);
});

test('emptying the shelf during a refresh puts nothing back', async () => {
  const answer = Promise.withResolvers<string>();
  const app = await twoStoreShelf(() => answer.promise);
  await app.click(REFRESH);
  await app.click('button.danger');
  await app.click('button.danger');
  const cleared = app.text('.notice');
  answer.resolve(KINDLE_WITH_NEWS);
  await app.settle();
  assert.equal(app.titles().length, 0);
  assert.equal(app.callsOf('collect_from_store').length, 1);
  assert.doesNotMatch(app.saved() ?? '', /B00000000/);
  assert.equal(app.text('.notice'), cleared);
  const read = 'button.store-collect[data-store="kindle"]';
  assert.ok(!app.is(read, '[disabled]'));
});

test('with saving off a refresh changes the shelf only while open', async () => {
  const app = await twoStoreShelf((store) =>
    store === 'kindle' ? KINDLE_WITH_NEWS : ONE_KOBO_BOOK,
  );
  await app.check('input.persist', false);
  await app.refreshList();
  assert.equal(app.titles().length, 3);
  assert.equal(app.saved(), null);
  assert.equal(app.saved(PERSIST_KEY), '0');
});
