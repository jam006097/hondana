import assert from 'node:assert/strict';
import test from 'node:test';
import {
  book,
  kindleBook,
  listOf,
  recentListOf,
  TWO_KINDLE_BOOKS,
} from './books.ts';
import { openApp } from './harness.ts';

const LINKS = '.book .links a';
const SEARCH = 'input[type=search]';
const KOBO_SHELF = 'https://books.rakuten.co.jp/e-book/kobo/library/';

async function threeBooksFromTwoStores() {
  const app = await openApp();
  await app.collect('kindle', TWO_KINDLE_BOOKS);
  const garden = book('k9', 'Plain Garden', { authors: ['Rin Mori'] });
  await app.collect('kobo', listOf('kobo', [garden]));
  return app;
}

test('starts empty and explains what is stored', async () => {
  const app = await openApp();
  assert.equal(app.text('h1'), '電子書籍まとめ本棚');
  assert.equal(app.text('.counts'), '表示 0冊');
  assert.equal(app.all('.book').length, 0);
  assert.match(app.text('.site-footer'), /ログイン情報をアプリは扱いません/);
  assert.match(app.text('.site-footer'), /このパソコンの外へ送りません/);
});

test('shows Kindle books with links to their reader', async () => {
  const app = await openApp();
  await app.collect('kindle', TWO_KINDLE_BOOKS);
  assert.equal(app.text('.notice'), 'Kindleから2冊を取り込みました');
  assert.deepEqual(app.titles(), ['テストの架空読本', 'リフォームの架空読本']);
  const links = [2, 1].map(
    (n) => `https://read.amazon.co.jp/?asin=B00000000${String(n)}`,
  );
  assert.deepEqual(app.attributes(LINKS, 'href'), links);
  assert.deepEqual(app.attributes('.book a.open-cover', 'href'), links);
  assert.deepEqual(app.attributes(LINKS, 'aria-label'), [
    'Kindleで開く',
    'Kindleで開く（30%）',
  ]);
});

test('links leave the app without telling where from', async () => {
  const app = await openApp();
  await app.collect('kindle', TWO_KINDLE_BOOKS);
  const both = <T>(value: T) => [value, value];
  assert.deepEqual(app.attributes(LINKS, 'rel'), both('noopener noreferrer'));
  assert.deepEqual(app.attributes(LINKS, 'target'), both('_blank'));
});

test('a cover, a blank cover and the progress are shown', async () => {
  const app = await openApp();
  await app.collect('kindle', TWO_KINDLE_BOOKS);
  const cover = 'https://m.media-amazon.com/a.jpg';
  assert.equal(app.attribute('img.cover', 'src'), cover);
  assert.deepEqual(app.texts('.book .progress'), ['30%']);
  assert.deepEqual(app.texts('.cover-blank'), ['テストの架空読本']);
});

test('merges the same book from both stores into one card', async () => {
  const app = await openApp();
  const title = 'テストの架空読本';
  const kindle = kindleBook(2, title, { authors: 'Kai Bell' });
  const kobo = book('k1', title, { authors: ['Ｋａｉ Ｂｅｌｌ'] });
  await app.collect('kindle', listOf('kindle', [kindle]));
  await app.collect('kobo', listOf('kobo', [kobo]));
  assert.equal(app.all('.book').length, 1);
  assert.deepEqual(app.attributes(LINKS, 'aria-label'), [
    'Kindleで開く',
    '楽天Koboで開く',
  ]);
  assert.equal(app.text('.counts'), 'Kindle 1冊・楽天Kobo 1冊・表示 1冊');
});

test('never renders links that are not https store pages', async () => {
  const app = await openApp();
  const bad = book('a', '危ない本', { url: 'javascript:alert(1)' });
  const coverUrl = 'https://evil.example/x.jpg';
  const plain = book('b', '普通の本', { coverUrl });
  await app.collect('kobo', listOf('kobo', [bad, plain]));
  assert.deepEqual(app.titles(), ['危ない本', '普通の本']);
  const hrefs = app.attributes(LINKS, 'href');
  assert.deepEqual(hrefs, [KOBO_SHELF, KOBO_SHELF]);
  assert.equal(app.all('img.cover').length, 0);
  assert.equal(app.all('a[href^="javascript:"]').length, 0);
});

test('search ignores full-width letters and case', async () => {
  const app = await threeBooksFromTwoStores();
  await app.input(SEARCH, 'ＰＬＡＩＮ');
  assert.deepEqual(app.titles(), ['Plain Garden']);
});

test('sorting by author orders books by author name', async () => {
  const app = await threeBooksFromTwoStores();
  await app.choose('select.sort', 'author');
  assert.deepEqual(app.titles(), [
    'テストの架空読本',
    'リフォームの架空読本',
    'Plain Garden',
  ]);
});

test('filtering by store says how many are shown', async () => {
  const app = await threeBooksFromTwoStores();
  await app.click('.store-chip[data-store="kobo"]');
  assert.deepEqual(app.titles(), ['Plain Garden']);
  assert.equal(app.text('.counts'), 'Kindle 2冊・楽天Kobo 1冊・表示 1冊');
});

test('an empty shelf shows how to use it', async () => {
  const app = await openApp();
  assert.equal(
    app.text('.empty'),
    'まだ本がありません。上の「…から読み込む」を押すと、ここに並びます。',
  );
  assert.ok(app.is('details.how-to', '[open]'));
});

test('once books are on the shelf the how-to folds away', async () => {
  const app = await openApp();
  await app.collect('kindle', TWO_KINDLE_BOOKS);
  assert.equal(app.all('.empty').length, 0);
  assert.ok(!app.is('details.how-to', '[open]'));
  assert.equal(app.text('details.how-to summary'), '使い方');
});

test('a search with no match says so', async () => {
  const app = await openApp();
  await app.collect('kindle', TWO_KINDLE_BOOKS);
  await app.input(SEARCH, '存在しない本');
  assert.equal(
    app.text('.empty'),
    '条件に合う本がありません。検索語や絞り込みを変えるか、「サンプルも表示」があれば押してください。',
  );
});

test('the store filter shows how many books each store has', async () => {
  const app = await openApp();
  await app.collect('kindle', TWO_KINDLE_BOOKS);
  assert.deepEqual(app.texts('.store-chip'), ['すべて', 'Kindle 2']);
  const pressed = () => app.attributes('.store-chip', 'aria-pressed');
  assert.deepEqual(pressed(), ['true', 'false']);
  await app.click('.store-chip[data-store="kindle"]');
  assert.deepEqual(pressed(), ['false', 'true']);
});

test('the shelf starts sorted by recently opened books', async () => {
  const app = await openApp();
  assert.equal(app.value('select.sort'), 'recent');
  const last = kindleBook(2, 'んー最後の名前の本');
  const first = kindleBook(1, 'あー最初の名前の本');
  await app.collect('kindle', recentListOf('kindle', [last, first]));
  assert.deepEqual(app.titles(), [last.title, first.title]);
  await app.choose('select.sort', 'title');
  assert.deepEqual(app.titles(), [first.title, last.title]);
});

test('recently opened books have a row that search hides', async () => {
  const app = await openApp();
  const books = [kindleBook(2, '最近の本'), kindleBook(1, '前の本')];
  await app.collect('kindle', recentListOf('kindle', books));
  const recent = app.texts('.recent-row .book .title');
  assert.deepEqual(recent, ['最近の本', '前の本']);
  await app.input(SEARCH, '前');
  assert.equal(app.all('.recent-row').length, 0);
});

test('honto books are shelved with the other stores', async () => {
  const app = await openApp();
  const honto = book(12345678, 'テストの架空読本', { authors: 'Kai Bell' });
  await app.collect('honto', listOf('honto', [honto]));
  await app.collect('kindle', TWO_KINDLE_BOOKS);
  assert.equal(app.text('.counts'), 'Kindle 2冊・honto 1冊・表示 2冊');
  assert.deepEqual(app.attributes(LINKS, 'aria-label'), [
    'Kindleで開く',
    'hontoで開く',
    'Kindleで開く（30%）',
  ]);
  const shelf = 'https://honto.jp/my/shelf.html';
  assert.equal(app.attribute(`${LINKS}.honto`, 'href'), shelf);
  const chips = ['すべて', 'Kindle 2', 'honto 1'];
  assert.deepEqual(app.texts('.store-chip'), chips);
});

test('samples stay hidden until asked for', async () => {
  const app = await openApp();
  assert.equal(app.all('.samples-toggle').length, 0);
  const books = [
    book('a', '架空の漫画 1'),
    book('b', '架空の漫画 1', { sample: true }),
    book('c', '別の見本', { sample: true, authors: '佐藤' }),
    book('d', '架空の雑誌【期間限定無料】', { authors: '鈴木' }),
  ];
  await app.collect('kobo', listOf('kobo', books));
  assert.deepEqual(app.titles(), ['架空の漫画 1']);
  const hidden = /1冊を取り込みました（ほかにサンプル3冊。初めは隠しています）/;
  assert.match(app.text('.notice'), hidden);
  assert.equal(app.text('.samples-toggle'), 'サンプルも表示 2');
  await app.click('.samples-toggle');
  assert.ok(app.is('.samples-toggle', '[aria-pressed="true"]'));
  const shown = ['別の見本', '架空の漫画 1', '架空の雑誌【期間限定無料】'];
  assert.deepEqual(app.titles().sort(), shown.sort());
  assert.equal(app.all('.shelf .sample-mark').length, 2);
  await app.click('.samples-toggle');
  assert.deepEqual(app.titles(), ['架空の漫画 1']);
});
