import assert from 'node:assert/strict';
import test from 'node:test';
import type { StoreCode } from './books.ts';
import { book, kindleBook, listOf } from './books.ts';
import type { App } from './harness.ts';
import { openApp, refusing } from './harness.ts';

const LOGIN = 'store-login';
const FIVE_MINUTES = 5 * 60 * 1000;
const LABELS = { kindle: 'Kindle', kobo: '楽天Kobo', honto: 'honto' };
const OPENS = { kindle: 'open_kindle_book', kobo: 'open_in_reader' };

function command(store: StoreCode): string {
  return store === 'kindle' ? OPENS.kindle : OPENS.kobo;
}

function asked(store: StoreCode): string {
  const label = LABELS[store];
  return `開いた窓で${label}にログインしてください。ログインが済むと、この本が開きます`;
}

function twoBooks(store: StoreCode): string {
  if (store === 'kindle') {
    return listOf(store, [
      kindleBook(1, 'あ・先の本'),
      kindleBook(2, 'い・後の本'),
    ]);
  }
  const [first, second] =
    store === 'honto'
      ? ([11111111, 22222222] as const)
      : (['k1', 'k2'] as const);
  return listOf(store, [book(first, 'あ・先の本'), book(second, 'い・後の本')]);
}

async function refusedShelf(store: StoreCode): Promise<App> {
  const replies = { [command(store)]: refusing(asked(store)) };
  const app = await openApp({ replies });
  await app.collect(store, twoBooks(store));
  await app.openTitled('い・後の本');
  return app;
}

function opensFine(app: App, store: StoreCode): void {
  app.fake.replies[command(store)] = () => null;
}

function opened(app: App, store: StoreCode) {
  return app.callsOf(command(store));
}

for (const store of ['kindle', 'kobo', 'honto'] as const) {
  test(`${store}: a book behind an ended login asks to log in`, async () => {
    const app = await refusedShelf(store);
    assert.equal(app.text('.opening .notice'), asked(store));
    assert.deepEqual(app.titles(), ['あ・先の本', 'い・後の本']);
    assert.equal(app.callsOf('open_store_page').length, 0);
  });

  test(`${store}: the book opens itself once the login is done`, async () => {
    const app = await refusedShelf(store);
    opensFine(app, store);
    await app.hear(LOGIN, `${store} library`);
    const [first, again] = opened(app, store);
    assert.deepEqual(again?.args, first?.args);
    assert.deepEqual(app.titles(), ['い・後の本', 'あ・先の本']);
    assert.equal(app.all('.opening').length, 0);
  });
}

test('a login done in another store opens nothing', async () => {
  const app = await refusedShelf('kobo');
  await app.hear(LOGIN, 'honto library');
  assert.equal(opened(app, 'kobo').length, 1);
});

test('pressing another book forgets the one waiting for a login', async () => {
  const app = await refusedShelf('honto');
  opensFine(app, 'honto');
  await app.openTitled('あ・先の本');
  await app.hear(LOGIN, 'honto library');
  const ids = opened(app, 'honto').map((call) => call.args?.['id']);
  assert.deepEqual(ids, ['22222222', '11111111']);
});

test('a book waits for a login for five minutes at most', async () => {
  const app = await refusedShelf('kindle');
  opensFine(app, 'kindle');
  await app.pass(FIVE_MINUTES);
  await app.hear(LOGIN, 'kindle library');
  assert.equal(opened(app, 'kindle').length, 1);
});

test('a Kindle reader closed before it settled is not counted', async () => {
  const replies = {
    open_kindle_book: refusing('ログインの窓が閉じられました'),
  };
  const app = await openApp({ replies });
  await app.collect('kindle', twoBooks('kindle'));
  await app.openTitled('い・後の本');
  assert.equal(app.callsOf('open_store_page').length, 0);
  assert.deepEqual(app.titles(), ['あ・先の本', 'い・後の本']);
});
