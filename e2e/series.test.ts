import assert from 'node:assert/strict';
import test from 'node:test';
import { book, kindleBook, listOf } from './books.ts';
import { openApp } from './harness.ts';

const GROUPING = 'select.grouping';
const READER = 'https://read.amazon.co.jp';
const COMIC_READER = `${READER}/kindle-library/manga-wr/B000000005`;
const COVER = 'https://m.media-amazon.com/2.jpg';

const SERIES_BOOKS = listOf('kindle', [
  kindleBook(5, '架空の冒険（１０） (架空コミックス)', {
    readerUrl: COMIC_READER,
  }),
  kindleBook(2, '架空の冒険（２） (架空コミックス)', { productUrl: COVER }),
  kindleBook(3, '山田の随筆'),
  kindleBook(4, '別の本', { authors: '佐藤' }),
]);

async function shelfWithSeries() {
  const app = await openApp();
  await app.collect('kindle', SERIES_BOOKS);
  return app;
}

async function seriesFromTwoStores() {
  const app = await openApp();
  const authors = ['山田:佐藤:'];
  const tail = '(架空コミックス) (Japanese Edition)';
  const kindle = [
    kindleBook(8, `架空不動産（１８） ${tail}`, { authors }),
    kindleBook(2, `架空不動産（２） ${tail}`, { authors }),
  ];
  const coverUrl = 'https://tshop.r10s.jp/1.jpg';
  const both = { authors: '山田/佐藤' };
  const kobo = [
    book('k1', '架空不動産（１）', { ...both, coverUrl }),
    book('k2', '架空不動産（２）', both),
  ];
  await app.collect('kindle', listOf('kindle', kindle));
  await app.collect('kobo', listOf('kobo', kobo));
  return app;
}

test('one series from both stores becomes one tile', async () => {
  const app = await seriesFromTwoStores();
  assert.deepEqual(app.texts('.bundle-name'), ['架空不動産']);
  assert.equal(app.text('.bundle .count-badge'), '3冊');
  assert.deepEqual(app.texts('.store-counts .badge'), [
    'Kindle 2冊',
    '楽天Kobo 2冊',
  ]);
  const covers = app.attributes('.bundle img.cover', 'src');
  assert.deepEqual(covers, ['https://tshop.r10s.jp/1.jpg']);
});

test('inside the series each volume shows its stores', async () => {
  const app = await seriesFromTwoStores();
  await app.click('.bundle-open');
  const stores = app
    .all('.series .book')
    .map((volume) =>
      [...volume.querySelectorAll('.links a')].map((a) => a.textContent),
    );
  assert.deepEqual(stores, [['楽天Kobo'], ['Kindle', '楽天Kobo'], ['Kindle']]);
});

test('a series is one tile with covers and a book count', async () => {
  const app = await shelfWithSeries();
  assert.equal(app.value(GROUPING), 'series');
  assert.deepEqual(app.texts('.bundle-name'), ['架空の冒険']);
  assert.equal(app.text('.bundle .count-badge'), '2冊');
  assert.equal(app.text('.bundle .authors'), '山田');
  assert.deepEqual(app.attributes('.bundle img.cover', 'src'), [COVER]);
  assert.deepEqual(app.titles(), ['別の本', '山田の随筆']);
  assert.equal(app.text('.counts'), 'Kindle 4冊・表示 4冊');
});

test('choosing a series shows only its volumes in order', async () => {
  const app = await shelfWithSeries();
  await app.click('.bundle-open');
  assert.equal(app.text('.series-name'), '架空の冒険');
  assert.equal(app.text('.series-summary'), '2冊・山田');
  assert.deepEqual(app.titles(), [
    '架空の冒険（２） (架空コミックス)',
    '架空の冒険（１０） (架空コミックス)',
  ]);
  assert.ok(app.is('.browse', '[hidden]'));
  assert.equal(app.document.activeElement, app.one('.series-name'));
});

test('going back returns to the same place', async () => {
  const app = await shelfWithSeries();
  Object.assign(app.fake.window, { scrollY: 640 });
  await app.click('.bundle-open');
  assert.deepEqual(app.fake.scrolls, ['.shelf-panel']);
  await app.click('button.back');
  assert.equal(app.all('.series-name').length, 0);
  assert.ok(!app.is('.browse', '[hidden]'));
  assert.deepEqual(app.fake.scrolls, ['.shelf-panel', 640]);
});

test('comics open in the reader the store named', async () => {
  const app = await shelfWithSeries();
  await app.click('.bundle-open');
  assert.deepEqual(app.attributes('.series .links a', 'href'), [
    `${READER}/?asin=B000000002`,
    COMIC_READER,
  ]);
});

test('the grouping can be authors or turned off', async () => {
  const app = await shelfWithSeries();
  await app.choose(GROUPING, 'author');
  assert.deepEqual(app.texts('.bundle-name'), ['山田']);
  assert.equal(app.text('.bundle .count-badge'), '3冊');
  await app.choose(GROUPING, 'none');
  assert.equal(app.all('.bundle').length, 0);
  assert.equal(app.titles().length, 4);
  await app.choose(GROUPING, 'series');
  assert.equal(app.all('.bundle').length, 1);
});

test('the choices are still selected after coming back', async () => {
  const app = await shelfWithSeries();
  await app.choose(GROUPING, 'author');
  await app.choose('select.sort', 'author');
  await app.click('.bundle-open');
  await app.click('button.back');
  assert.equal(app.value(GROUPING), 'author');
  assert.equal(app.value('select.sort'), 'author');
  const chosen = '.store-chip[aria-pressed="true"]';
  assert.deepEqual(app.attributes(chosen, 'data-store'), ['all']);
});

test('a search lists the matching volumes themselves', async () => {
  const app = await shelfWithSeries();
  await app.input('input[type=search]', '冒険');
  assert.equal(app.all('.bundle').length, 0);
  assert.equal(app.titles().length, 2);
  await app.input('input[type=search]', '');
  assert.equal(app.all('.bundle').length, 1);
});

test('a series tile says which volumes are missing', async () => {
  const app = await openApp();
  const owned = [1, 2, 4, 5].map((n) =>
    kindleBook(n, `架空の冒険 ${String(n)}`),
  );
  await app.collect('kindle', listOf('kindle', owned));
  assert.equal(app.text('.bundle .missing'), '3巻が抜けています');
});
