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

const ASK_EVERY_MS = 15 * 60 * 1000;

async function savedShelf(peek_store: string | Handler) {
  const first = await openApp();
  await first.collect('kindle', ONE_KINDLE_BOOK);
  return reopened(first, { peek_store });
}

const numbered = (store: StoreCode, ...order: number[]) =>
  recentListOf(
    store,
    order.map((n) =>
      store === 'kindle'
        ? kindleBook(n, `本${String(n)}`)
        : book(n, `${store}${String(n)}`),
    ),
  );

test('asks before adding the new books it found', async () => {
  const fresh = [kindleBook(1, '架空の本'), kindleBook(9, '架空の新刊')];
  const app = await savedShelf(listOf('kindle', fresh));
  await app.quietCheck();
  assert.deepEqual(app.callsOf('peek_store'), [
    { command: 'peek_store', args: { store: 'kindle' } },
  ]);
  assert.equal(app.titles().length, 1);
  assert.equal(
    app.text('.new-books p'),
    'Kindleで新しい本が1冊見つかりました。本棚に反映しますか？',
  );
  await app.click('button.accept-new');
  assert.equal(app.titles().length, 2);
  assert.equal(app.all('.new-books').length, 0);
});

test('it does not ask the stores too often', async () => {
  const app = await savedShelf(ONE_KINDLE_BOOK);
  const repeating = app.fake.timers.filter((timer) => timer.repeats);
  assert.ok(repeating.length > 0);
  assert.ok(repeating.every((timer) => timer.ms >= ASK_EVERY_MS));
});

test('declining leaves the shelf as it was', async () => {
  const app = await savedShelf(listOf('kindle', [kindleBook(9, '新刊')]));
  await app.quietCheck();
  const question = /新しい本が1冊、なくなった本が1冊/;
  assert.match(app.text('.new-books p'), question);
  await app.click('button.decline-new');
  assert.deepEqual(app.titles(), ['架空の本']);
  assert.equal(app.all('.new-books').length, 0);
});

for (const [found, reply] of [
  ['nothing new', ONE_KINDLE_BOOK],
  ['only books gone', listOf('kindle', [])],
  ['no login', refusing('ログインしてください')],
] as const) {
  test(`a check that finds ${found} says nothing`, async () => {
    const app = await savedShelf(reply);
    await app.quietCheck();
    assert.equal(app.callsOf('peek_store').length, 1);
    assert.equal(app.all('.new-books').length, 0);
    assert.equal(app.text('.notice'), '');
    assert.deepEqual(app.titles(), ['架空の本']);
  });
}

test('books read elsewhere come to the front unasked', async () => {
  const first = await openApp();
  await first.collect('kindle', numbered('kindle', 1, 2));
  const peek_store = numbered('kindle', 2, 1);
  const app = await reopened(first, { peek_store });
  assert.deepEqual(app.titles(), ['本1', '本2']);
  await app.quietCheck();
  assert.deepEqual(app.titles(), ['本2', '本1']);
  assert.equal(app.all('.new-books').length, 0);
});

test('a check begun before opening does not undo it', async () => {
  const answer = Promise.withResolvers<string>();
  const peek_store = () => answer.promise;
  const app = await openApp({ replies: { peek_store } });
  const list = numbered('kindle', 1, 2, 3);
  await app.collect('kindle', list);
  await app.startQuietCheck();
  await app.openTitled('本3');
  assert.deepEqual(app.titles(), ['本3', '本1', '本2']);
  answer.resolve(list);
  await app.pause();
  assert.equal(app.callsOf('peek_store').length, 1);
  assert.deepEqual(app.titles(), ['本3', '本1', '本2']);
});

test('an unanswered question does not stop other stores', async () => {
  const first = await openApp();
  await first.collect('kindle', numbered('kindle', 1, 2));
  await first.collect('kobo', numbered('kobo', 1, 2));
  const app = await reopened(first, {
    peek_store: ({ store }) =>
      store === 'kindle' ? numbered('kindle', 9, 1, 2) : numbered('kobo', 2, 1),
  });
  await app.quietCheck();
  assert.equal(app.all('.new-books').length, 1);
  assert.equal(app.titles()[0], 'kobo2');
});
