import assert from 'node:assert/strict';
import test from 'node:test';
import { book, kindleBook, listOf, recentListOf } from './books.ts';
import { openApp, refusing, reopened } from './harness.ts';

const FIRST_COVER = '.shelf .book a.open-cover';
const HONTO_BOOKS = listOf('honto', [
  book(1, 'ん・最後の本'),
  book(2, '別の本'),
]);

const threeOf = (make: typeof book | typeof kindleBook) => [
  make(1, '本A'),
  make(2, '本B'),
  make(3, '本C'),
];
const numbered = (...order: number[]) =>
  recentListOf(
    'kindle',
    order.map((n) => kindleBook(n, `本${String(n)}`)),
  );

test('a volume opens from its series, which stays open', async () => {
  const app = await openApp();
  const volumes = [1, 2, 3].map((n) => book(n, `架空の漫画 ${String(n)}`));
  await app.collect('honto', listOf('honto', volumes));
  await app.click('.bundle-open');
  app.all('.series .book a.open-cover')[1]?.click();
  await app.settle();
  assert.deepEqual(app.fake.calls, [
    { command: 'open_in_reader', args: { store: 'honto', id: '2' } },
  ]);
  assert.equal(app.all('.series').length, 1);
});

for (const store of ['kindle', 'kobo'] as const) {
  test(`${store}: a late store keeps the opened book first`, async () => {
    const make = store === 'kindle' ? kindleBook : book;
    const same = recentListOf(store, threeOf(make));
    const app = await openApp();
    await app.collect(store, same);
    await app.openTitled('本C');
    await app.refreshList();
    assert.equal(app.callsOf('collect_from_store').length, 1);
    assert.deepEqual(app.titles(), ['本C', '本A', '本B']);
  });
}

test('the first list of a store keeps the opened book first', async () => {
  const app = await openApp();
  await app.collect('honto', HONTO_BOOKS);
  await app.openTitled('ん・最後の本');
  const kobo = recentListOf('kobo', [book('a', 'あ・初めの本')]);
  await app.collect('kobo', kobo);
  const first = app.titles().slice(0, 2);
  assert.deepEqual(first, ['ん・最後の本', 'あ・初めの本']);
});

test('with a store chosen, the cover opens its copy', async () => {
  const app = await openApp();
  await app.collect('kindle', listOf('kindle', [kindleBook(1, '両方の本')]));
  await app.collect('kobo', listOf('kobo', [book('x', '両方の本')]));
  await app.click('.store-chip[data-store="kobo"]');
  await app.click(FIRST_COVER);
  assert.deepEqual(app.fake.calls, [
    { command: 'open_in_reader', args: { store: 'kobo', id: 'x' } },
  ]);
});

test('bought books that mention free things stay on the shelf', async () => {
  const titles = [
    '架空の言語入門【サンプルコードつき】',
    '架空の言語入門（サンプルコード対応）',
    'はじめての架空計算（無料アプリで始める）',
    '架空の試験対策［無料動画つき］',
    '架空の全集（立ち読み厳禁）',
  ];
  const app = await openApp();
  const books = titles.map((title, i) =>
    book(`a${String(i)}`, title, { authors: `著者${String(i)}` }),
  );
  await app.collect('kobo', recentListOf('kobo', books));
  assert.deepEqual(app.titles(), titles);
});

for (const [title, more] of [
  ['架空の漫画 1 試し読み版', {}],
  ['架空の漫画 1 立ち読み版', {}],
  ['架空の漫画 1', { authors: '', sample: true }],
] as const) {
  const kind = JSON.stringify([title, more]);
  test(`no sample beside the bought book: ${kind}`, async () => {
    const app = await openApp();
    const other = { sample: true, authors: '佐藤' };
    const books = [
      book('a', '架空の漫画 1'),
      book('s', title, more),
      book('t', '単独の見本', other),
    ];
    await app.collect('kobo', recentListOf('kobo', books));
    await app.click('.samples-toggle');
    const shown = app.titles().sort();
    assert.deepEqual(shown, ['単独の見本', '架空の漫画 1'].sort());
  });
}

test('samples answer to the search and hide again', async () => {
  const app = await openApp();
  const sample = book('s', '単独の見本', { sample: true });
  await app.collect('kobo', listOf('kobo', [book('a', '買った本'), sample]));
  assert.deepEqual(app.titles(), ['買った本']);
  await app.click('.samples-toggle');
  await app.input('input[type=search]', '見本');
  assert.deepEqual(app.titles(), ['単独の見本']);
  await app.click('.samples-toggle');
  assert.deepEqual(app.titles(), []);
});

test('after a login ran out, the book can be pressed again', async () => {
  const open_in_reader = refusing('ログインしてください');
  const app = await openApp({ replies: { open_in_reader } });
  await app.collect('honto', HONTO_BOOKS);
  for (const pressed of [1, 2]) {
    await app.click(FIRST_COVER);
    assert.match(app.text('.opening'), /ログイン/);
    assert.equal(app.fake.calls.length, pressed);
  }
});

test('a book opened between two refreshes stays first', async () => {
  const app = await openApp();
  await app.collect('kindle', numbered(1, 2, 3));
  app.fake.replies['collect_from_store'] = numbered(1, 9, 2, 3);
  await app.refreshList();
  await app.openTitled('本3');
  app.fake.replies['collect_from_store'] = numbered(3, 1, 9, 2);
  await app.refreshList();
  assert.deepEqual(app.titles(), ['本3', '本1', '本9', '本2']);
});

test('the order survives closing and opening the app', async () => {
  const app = await openApp();
  await app.collect('kindle', numbered(1, 2, 3));
  const kobo = [book('a', 'R1'), book('b', 'R2')];
  await app.collect('kobo', recentListOf('kobo', kobo));
  await app.openTitled('本3');
  await app.openTitled('R2');
  const before = app.titles();
  assert.deepEqual(before.slice(0, 2), ['R2', '本3']);
  assert.deepEqual((await reopened(app)).titles(), before);
});

for (const readable of [true, false]) {
  const reply = readable ? 'a list' : 'an unknown reply';
  test(`${reply} after clearing brings nothing back`, async () => {
    const answer = Promise.withResolvers<string>();
    const app = await openApp();
    await app.collect('kindle', numbered(1));
    app.fake.replies['collect_from_store'] = () => answer.promise;
    await app.click('button.refresh-list');
    await app.click('button.danger');
    await app.click('button.danger');
    assert.deepEqual(app.titles(), []);
    if (readable) {
      answer.resolve(numbered(1));
    } else {
      answer.reject('Kindleの返事を読めませんでした');
    }
    await app.settle();
    assert.equal(app.callsOf('collect_from_store').length, 1);
    assert.deepEqual(app.titles(), []);
    assert.doesNotMatch(app.text('.notice'), /そのままにしました/);
  });
}
