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
import { openApp, refusing, reopened } from './harness.ts';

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
const NOTHING_NEW =
  '一覧を更新しました。増えた本・なくなった本はありませんでした';

const numbered = (...order: number[]) =>
  recentListOf(
    'kindle',
    order.map((n) => kindleBook(n, `本${String(n)}`)),
  );

async function kindleShelf(collect_from_store: string | Handler) {
  const first = await openApp();
  await first.collect('kindle', ONE_KINDLE_BOOK);
  return reopened(first, { collect_from_store });
}

async function twoStoreShelf(answer: (store: StoreCode) => unknown) {
  const first = await openApp();
  await first.collect('kindle', ONE_KINDLE_BOOK);
  await first.collect('kobo', ONE_KOBO_BOOK);
  return reopened(first, {
    collect_from_store: ({ store }) => answer(store as StoreCode),
  });
}

test('the app never reads the stores on its own', async () => {
  const app = await kindleShelf(ONE_KINDLE_BOOK);
  assert.ok(app.fake.timers.every((timer) => !timer.repeats));
  app.fake.timers.forEach((timer) => {
    timer.run();
  });
  await app.pause();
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
  const news = '一覧を更新しました（Kindle 新しく1冊）';
  assert.equal(app.text('.notice'), news);
});

test('stopping partway says what was already updated', async () => {
  const app = await twoStoreShelf((store) =>
    store === 'kindle' ? KINDLE_WITH_NEWS : refusing('ログインしてください')(),
  );
  await app.refreshList();
  assert.equal(
    app.text('.notice'),
    'Kindle（新しく1冊）は更新しました。楽天Koboで止まりました。ログインしてください',
  );
  assert.ok(app.titles().includes('架空の新刊'));
});

test('a store with no readable books keeps its books', async () => {
  const app = await twoStoreShelf((store) =>
    store === 'kindle' ? listOf('kindle', []) : KOBO_WITH_NEWS,
  );
  await app.refreshList();
  assert.equal(app.callsOf('collect_from_store').length, 2);
  const shown = ['架空の本', '架空の漫画', '架空の続き'];
  assert.deepEqual(app.titles().sort(), shown.sort());
  assert.equal(
    app.text('.notice'),
    '一覧を更新しました（楽天Kobo 新しく1冊）。Kindleは一覧から本を読み取れなかったので、本棚の本はそのままにしました。本当に0冊になった時は「Kindleから読み込む」で空にできます',
  );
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
});

test('an empty shelf offers no refresh button', async () => {
  assert.equal((await openApp()).all(REFRESH).length, 0);
});

test('a store that cannot be read stops and says why', async () => {
  const reason = '開いた窓でKindleにログインしてください';
  const app = await kindleShelf(refusing(reason));
  await app.refreshList();
  assert.equal(app.text('.notice'), `Kindleで止まりました。${reason}`);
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
  const app = await reopened(first, { collect_from_store: numbered(2, 1) });
  assert.deepEqual(app.titles(), ['本1', '本2']);
  await app.refreshList();
  assert.deepEqual(app.titles(), ['本2', '本1']);
  assert.equal(app.text('.notice'), NOTHING_NEW);
});

test('a refresh begun before opening does not undo it', async () => {
  const answer = Promise.withResolvers<string>();
  const list = numbered(1, 2, 3);
  const app = await openApp();
  await app.collect('kindle', list);
  app.fake.replies['collect_from_store'] = () => answer.promise;
  await app.click(REFRESH);
  await app.openTitled('本3');
  assert.deepEqual(app.titles(), ['本3', '本1', '本2']);
  answer.resolve(list);
  await app.pause(2);
  assert.equal(app.text('.notice'), NOTHING_NEW);
  assert.deepEqual(app.titles(), ['本3', '本1', '本2']);
});
