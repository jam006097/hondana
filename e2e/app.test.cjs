const test = require('node:test');
const assert = require('node:assert/strict');
const { openApp, kindlePayload, koboPayload } = require('./harness.cjs');


const twoKindleBooks = kindlePayload([
  { asin: 'B000000001', title: 'リフォームの架空読本', authors: 'Mia Ford', percentageRead: 30, productUrl: 'https://m.media-amazon.com/a.jpg' },
  { asin: 'B000000002', title: 'テストの架空読本', authors: 'Kai Bell' },
]);

test('starts empty and explains what is stored', async () => {
  const app = await openApp();
  assert.equal(app.text('h1'), '電子書籍まとめ本棚');
  assert.equal(app.text('.counts'), '表示 0冊');
  assert.equal(app.all('.book').length, 0);
  assert.match(app.text('.site-footer'), /ログイン情報をアプリは扱いません/);
  assert.match(app.text('.site-footer'), /このパソコンの外へ送りません/);
});

test('shows books sent from the Kindle library page with links to the store', async () => {
  const app = await openApp();
  await app.collect('kindle', twoKindleBooks);
  assert.equal(app.text('.notice'), 'Kindleから2冊を取り込みました');
  assert.deepEqual(app.titles(), ['テストの架空読本', 'リフォームの架空読本']);
  const links = app.all('.book .links a');
  assert.deepEqual(links.map((a) => a.getAttribute('aria-label')), ['Kindleで開く', 'Kindleで開く（30%）']);
  links.forEach((a) => {
    assert.match(a.href, /^https:\/\/read\.amazon\.co\.jp\/\?asin=B00000000[12]$/);
    assert.equal(a.rel, 'noopener noreferrer');
    assert.equal(a.target, '_blank');
  });
  assert.equal(app.all('img.cover')[0].getAttribute('src'), 'https://m.media-amazon.com/a.jpg');
  assert.deepEqual(app.all('.book a.open-cover').map((a) => a.href), links.map((a) => a.href));
  assert.deepEqual(app.all('.book .progress').map((el) => el.textContent.trim()), ['30%']);
  assert.deepEqual(app.all('.cover-blank').map((el) => el.textContent.trim()), ['テストの架空読本']);
});

test('merges the same book from both stores into one card', async () => {
  const app = await openApp();
  await app.collect('kindle', kindlePayload([{ asin: 'B000000002', title: 'テストの架空読本', authors: 'Kai Bell' }]));
  await app.collect('kobo', koboPayload([{ id: 'k1', title: 'テストの架空読本', authors: ['Ｋａｉ Ｂｅｌｌ'], url: 'https://books.rakuten.co.jp/rk/k1/' }]));
  assert.equal(app.all('.book').length, 1);
  assert.deepEqual(app.all('.book .links a').map((a) => a.getAttribute('aria-label')), ['Kindleで開く', '楽天Koboで開く']);
  assert.equal(app.text('.counts'), 'Kindle 1冊・楽天Kobo 1冊・表示 1冊');
});

test('never renders links that are not https store pages', async () => {
  const app = await openApp();
  await app.collect('kobo', koboPayload([
    { id: 'a', title: '危ない本', url: 'javascript:alert(1)' },
    { id: 'b', title: '普通の本', url: 'https://books.rakuten.co.jp/rk/b/', coverUrl: 'https://evil.example/x.jpg' },
  ]));
  assert.deepEqual(app.titles(), ['危ない本', '普通の本']);
  app.all('.book .links a').forEach((a) => assert.equal(a.href, 'https://books.rakuten.co.jp/e-book/kobo/library/'));
  assert.equal(app.all('img.cover').length, 0);
  assert.equal(app.all('a').filter((a) => (a.getAttribute('href') || '').startsWith('javascript:')).length, 0);
});

async function threeBooksFromTwoStores() {
  const app = await openApp();
  await app.collect('kindle', twoKindleBooks);
  await app.collect('kobo', koboPayload([{ id: 'k9', title: 'Plain Garden', authors: ['Rin Mori'], url: 'https://books.rakuten.co.jp/rk/k9/' }]));
  return app;
}

test('search ignores full-width letters and case', async () => {
  const app = await threeBooksFromTwoStores();
  await app.input('input[type=search]', 'ＰＬＡＩＮ');
  assert.deepEqual(app.titles(), ['Plain Garden']);
});

test('sorting by author orders books by author name', async () => {
  const app = await threeBooksFromTwoStores();
  await app.choose('select.sort', 'author');
  assert.deepEqual(app.titles(), ['テストの架空読本', 'リフォームの架空読本', 'Plain Garden']);
});

test('filtering by store shows only that store and says how many are shown', async () => {
  const app = await threeBooksFromTwoStores();
  await app.click('.store-chip[data-store="kobo"]');
  assert.deepEqual(app.titles(), ['Plain Garden']);
  assert.equal(app.text('.counts'), 'Kindle 2冊・楽天Kobo 1冊・表示 1冊');
});

test('restores the shelf saved on the device', async () => {
  const first = await openApp();
  await first.collect('kindle', twoKindleBooks);
  await first.check('input.persist', true);
  const saved = {
    'hondana.persist': first.window.localStorage.getItem('hondana.persist'),
    'hondana.library.v1': first.window.localStorage.getItem('hondana.library.v1'),
  };
  const second = await openApp({ storage: saved });
  assert.equal(second.all('.book').length, 2);
  assert.equal(second.doc.querySelector('input.persist').checked, true);
});

test('clears the shelf', async () => {
  const app = await openApp();
  await app.collect('kindle', twoKindleBooks);
  await app.click('button.danger');
  assert.equal(app.all('.book').length, 2);
  assert.equal(app.text('button.danger'), 'もう一度押すと空にします');
  await app.click('button.danger');
  assert.equal(app.all('.book').length, 0);
  assert.equal(app.text('.notice'), '本棚を空にしました');
  assert.equal(app.text('button.danger'), '本棚を空にする');
});

test('no longer says Kobo is not ready', async () => {
  const app = await openApp();
  assert.doesNotMatch(app.doc.body.textContent, /準備中/);
});

test('a saved shelf that was changed to point elsewhere is not shown', async () => {
  const first = await openApp();
  await first.collect('kindle', twoKindleBooks);
  await first.check('input.persist', true);
  const original = first.window.localStorage.getItem('hondana.library.v1');
  const untouched = await openApp({ storage: { 'hondana.persist': '1', 'hondana.library.v1': original } });
  assert.equal(untouched.all('.book').length, 2);
  const saved = original.replaceAll('https://read.amazon.co.jp/', 'https://evil.example/');
  assert.notEqual(saved, original);
  const second = await openApp({ storage: { 'hondana.persist': '1', 'hondana.library.v1': saved } });
  assert.equal(second.all('.book').length, 0);
  assert.equal(second.all('a[href^="https://evil.example"]').length, 0);
});

test('a broken saved shelf starts empty instead of failing', async () => {
  const app = await openApp({ storage: { 'hondana.persist': '1', 'hondana.library.v1': '{broken' } });
  assert.equal(app.text('h1'), '電子書籍まとめ本棚');
  assert.equal(app.all('.book').length, 0);
});

test('clearing the shelf also clears the saved copy', async () => {
  const first = await openApp();
  await first.collect('kindle', twoKindleBooks);
  await first.check('input.persist', true);
  const before = await openApp({ storage: { 'hondana.persist': '1', 'hondana.library.v1': first.window.localStorage.getItem('hondana.library.v1') } });
  assert.equal(before.all('.book').length, 2);
  await first.click('button.danger');
  await first.click('button.danger');
  const second = await openApp({ storage: { 'hondana.persist': '1', 'hondana.library.v1': first.window.localStorage.getItem('hondana.library.v1') } });
  assert.equal(second.all('.book').length, 0);
});

test('an empty shelf shows how to use it and says how to fill it', async () => {
  const app = await openApp();
  assert.equal(app.text('.empty'), 'まだ本がありません。上の「…から読み込む」を押すと、ここに並びます。');
  assert.equal(app.doc.querySelector('details.how-to').open, true);
});

test('once books are on the shelf the how-to folds away', async () => {
  const app = await openApp();
  await app.collect('kindle', twoKindleBooks);
  assert.equal(app.all('.empty').length, 0);
  const howTo = app.doc.querySelector('details.how-to');
  assert.ok(howTo);
  assert.equal(howTo.open, false);
  assert.equal(app.text('details.how-to summary'), '使い方');
});

test('a search with no match says so', async () => {
  const app = await openApp();
  await app.collect('kindle', twoKindleBooks);
  await app.input('input[type=search]', '存在しない本');
  assert.equal(app.text('.empty'), '条件に合う本がありません。検索語や絞り込みを変えるか、「サンプルも表示」があれば押してください。');
});

test('errors are shown differently from good news', async () => {
  const app = await openApp();
  await app.collect('kobo', twoKindleBooks);
  assert.ok(app.doc.querySelector('.notice').classList.contains('notice-error'));
  await app.collect('kindle', twoKindleBooks);
  assert.equal(app.doc.querySelector('.notice').classList.contains('notice-error'), false);
});

test('the search and the menus are named for screen readers', async () => {
  const app = await openApp();
  assert.equal(app.doc.querySelector('input[type=search]').getAttribute('aria-label'), '書名・著者で探す');
  assert.equal(app.doc.querySelector('select.sort').getAttribute('aria-label'), '並べ替え');
  assert.equal(app.doc.querySelector('.segmented').getAttribute('aria-label'), 'ストアで絞り込む');
  assert.equal(app.doc.querySelector('select.grouping').getAttribute('aria-label'), 'まとめ方');
});

test('reading the store again after clearing brings the books back', async () => {
  const app = await openApp();
  await app.collect('kindle', twoKindleBooks);
  await app.click('button.danger');
  await app.click('button.danger');
  await app.collect('kindle', twoKindleBooks);
  assert.equal(app.all('.book').length, 2);
});

const seriesBooks = kindlePayload([
  { asin: 'B000000010', title: '架空の冒険（１０） (架空コミックス)', authors: '山田', readerUrl: 'https://read.amazon.co.jp/kindle-library/manga-wr/B000000010' },
  { asin: 'B000000002', title: '架空の冒険（２） (架空コミックス)', authors: '山田', productUrl: 'https://m.media-amazon.com/2.jpg' },
  { asin: 'B000000003', title: '山田の随筆', authors: '山田' },
  { asin: 'B000000004', title: '別の本', authors: '佐藤' },
]);

test('books of one series from both stores become one tile', async () => {
  const app = await openApp();
  await app.collect('kindle', kindlePayload([
    { asin: 'B000000018', title: '架空不動産（１８） (架空コミックス) (Japanese Edition)', authors: ['山田:佐藤:'] },
    { asin: 'B000000002', title: '架空不動産（２） (架空コミックス) (Japanese Edition)', authors: ['山田:佐藤:'] },
  ]));
  await app.collect('kobo', koboPayload([
    { id: 'k1', title: '架空不動産（１）', authors: '山田/佐藤', coverUrl: 'https://tshop.r10s.jp/1.jpg' },
    { id: 'k2', title: '架空不動産（２）', authors: '山田/佐藤' },
  ]));
  assert.deepEqual(app.all('.bundle-name').map((el) => el.textContent.trim()), ['架空不動産']);
  assert.equal(app.text('.bundle .count-badge'), '3冊');
  assert.deepEqual(app.all('.store-counts .badge').map((el) => el.textContent), ['Kindle 2冊', '楽天Kobo 2冊']);
  assert.deepEqual(app.all('.bundle img.cover').map((el) => el.getAttribute('src')), ['https://tshop.r10s.jp/1.jpg']);
  await app.click('.bundle-open');
  assert.deepEqual(app.all('.series .book').map((el) => [...el.querySelectorAll('.links a')].map((a) => a.textContent)), [['楽天Kobo'], ['Kindle', '楽天Kobo'], ['Kindle']]);
});

test('a series is one tile with stacked covers and a book count', async () => {
  const app = await openApp();
  await app.collect('kindle', seriesBooks);
  assert.equal(app.doc.querySelector('select.grouping').value, 'series');
  assert.deepEqual(app.all('.bundle-name').map((el) => el.textContent.trim()), ['架空の冒険']);
  assert.equal(app.text('.bundle .count-badge'), '2冊');
  assert.equal(app.text('.bundle .authors'), '山田');
  assert.deepEqual(app.all('.bundle img.cover').map((el) => el.getAttribute('src')), ['https://m.media-amazon.com/2.jpg']);
  assert.deepEqual(app.titles(), ['別の本', '山田の随筆']);
  assert.equal(app.text('.counts'), 'Kindle 4冊・表示 4冊');
});

test('choosing a series shows only its volumes in order, and back returns to the same place', async () => {
  const app = await openApp();
  await app.collect('kindle', seriesBooks);
  app.window.scrollY = 640;
  await app.click('.bundle-open');
  await app.pause();
  assert.equal(app.text('.series-name'), '架空の冒険');
  assert.equal(app.text('.series-summary'), '2冊・山田');
  assert.deepEqual(app.titles(), ['架空の冒険（２） (架空コミックス)', '架空の冒険（１０） (架空コミックス)']);
  assert.equal(app.doc.querySelector('.browse').hidden, true);
  assert.equal(app.doc.activeElement, app.doc.querySelector('.series-name'));
  assert.deepEqual(app.scrolls, ['.shelf-panel']);
  await app.click('button.back');
  await app.pause();
  assert.equal(app.all('.series-name').length, 0);
  assert.equal(app.doc.querySelector('.browse').hidden, false);
  assert.deepEqual(app.scrolls, ['.shelf-panel', 640]);
});

test('comics open in the reader the store named', async () => {
  const app = await openApp();
  await app.collect('kindle', seriesBooks);
  await app.click('.bundle-open');
  const hrefs = app.all('.series .links a').map((a) => a.href);
  assert.deepEqual(hrefs, ['https://read.amazon.co.jp/?asin=B000000002', 'https://read.amazon.co.jp/kindle-library/manga-wr/B000000010']);
});

test('the grouping can be switched to authors or turned off', async () => {
  const app = await openApp();
  await app.collect('kindle', seriesBooks);
  await app.choose('select.grouping', 'author');
  assert.deepEqual(app.all('.bundle-name').map((el) => el.textContent.trim()), ['山田']);
  assert.equal(app.text('.bundle .count-badge'), '3冊');
  await app.choose('select.grouping', 'none');
  assert.equal(app.all('.bundle').length, 0);
  assert.equal(app.titles().length, 4);
  await app.choose('select.grouping', 'series');
  assert.equal(app.all('.bundle').length, 1);
});

test('the chosen grouping is still selected after coming back from a series', async () => {
  const app = await openApp();
  await app.collect('kindle', seriesBooks);
  await app.choose('select.grouping', 'author');
  await app.choose('select.sort', 'author');
  await app.click('.bundle-open');
  await app.click('button.back');
  assert.equal(app.doc.querySelector('select.grouping').value, 'author');
  assert.equal(app.doc.querySelector('select.sort').value, 'author');
  assert.equal(app.doc.querySelector('.store-chip[aria-pressed="true"]').dataset.store, 'all');
});

test('a search lists the matching volumes themselves', async () => {
  const app = await openApp();
  await app.collect('kindle', seriesBooks);
  await app.input('input[type=search]', '冒険');
  assert.equal(app.all('.bundle').length, 0);
  assert.equal(app.titles().length, 2);
  await app.input('input[type=search]', '');
  assert.equal(app.all('.bundle').length, 1);
});

test('a shelf saved by an older version opens the reader instead of the sales page', async () => {
  const saved = JSON.stringify({
    version: 1,
    holdings: [{ store: 'kindle', item_id: 'B000000001', title: '架空の本', authors: [], cover_url: null, percent_read: null, open_url: 'https://www.amazon.co.jp/dp/B000000001' }],
  });
  const app = await openApp({ storage: { 'hondana.persist': '1', 'hondana.library.v1': saved } });
  assert.deepEqual(app.all('.book .links a').map((a) => a.href), ['https://read.amazon.co.jp/?asin=B000000001']);
});

test('every question mark opens a short answer on the spot, one at a time', async () => {
  const app = await openApp();
  const buttons = app.all('.help-button');
  assert.ok(buttons.length >= 6);
  buttons.forEach((b) => assert.match(b.getAttribute('aria-label'), /^「.+」の説明$/));
  assert.equal(app.all('.help-bubble').length, 0);
  await app.click('.help-button[data-help="grouping"]');
  assert.equal(app.all('.help-bubble').length, 1);
  assert.match(app.text('.help-bubble'), /シリーズ/);
  assert.equal(app.doc.querySelector('.help-button[data-help="grouping"]').getAttribute('aria-expanded'), 'true');
  await app.click('.help-button[data-help="saving"]');
  assert.equal(app.all('.help-bubble').length, 1);
  assert.match(app.text('.help-bubble'), /このパソコン/);
  await app.click('.help-close');
  assert.equal(app.all('.help-bubble').length, 0);
});

test('a question mark answer closes with the Escape key', async () => {
  const app = await openApp();
  await app.click('.help-button[data-help="import"]');
  app.window.dispatchEvent(new app.window.KeyboardEvent('keydown', { key: 'Escape' }));
  await app.pause();
  assert.equal(app.all('.help-bubble').length, 0);
});

test('the store filter shows each store and how many books it has', async () => {
  const app = await openApp();
  await app.collect('kindle', twoKindleBooks);
  assert.deepEqual(app.all('.store-chip').map((b) => b.textContent.trim()), ['すべて', 'Kindle 2']);
  assert.equal(app.doc.querySelector('.store-chip[data-store="all"]').getAttribute('aria-pressed'), 'true');
  await app.click('.store-chip[data-store="kindle"]');
  assert.equal(app.doc.querySelector('.store-chip[data-store="kindle"]').getAttribute('aria-pressed'), 'true');
  assert.equal(app.doc.querySelector('.store-chip[data-store="all"]').getAttribute('aria-pressed'), 'false');
});

test('the shelf starts sorted by recently opened books', async () => {
  const app = await openApp();
  assert.equal(app.doc.querySelector('select.sort').value, 'recent');
  const recent = JSON.stringify({
    format: 'hondana-import',
    version: 1,
    store: 'kindle',
    order: 'recent',
    items: [
      { asin: 'B000000002', title: 'んー最後の名前の本' },
      { asin: 'B000000001', title: 'あー最初の名前の本' },
    ],
  });
  await app.collect('kindle', recent);
  assert.deepEqual(app.titles(), ['んー最後の名前の本', 'あー最初の名前の本']);
  await app.choose('select.sort', 'title');
  assert.deepEqual(app.titles(), ['あー最初の名前の本', 'んー最後の名前の本']);
});

test('the import area says how newly bought books get onto the shelf', async () => {
  const app = await openApp();
  assert.match(app.text('.refresh-hint'), /新しく買った本/);
});

test('the footer links to the open source licenses', async () => {
  const app = await openApp();
  assert.equal(app.doc.querySelector('a.licenses').getAttribute('href'), 'licenses.html');
});

test('honto lists sent from honto are shelved with the other stores', async () => {
  const app = await openApp();
  await app.collect('honto', JSON.stringify({
    format: 'hondana-import',
    version: 1,
    store: 'honto',
    items: [{ id: '12345678', title: 'テストの架空読本', authors: 'Kai Bell', coverUrl: 'https://image.honto.jp/item/1/x.jpg' }],
  }));
  await app.collect('kindle', twoKindleBooks);
  assert.equal(app.text('.counts'), 'Kindle 2冊・honto 1冊・表示 2冊');
  assert.deepEqual(app.all('.book .links a').map((a) => a.getAttribute('aria-label')), ['Kindleで開く', 'hontoで開く', 'Kindleで開く（30%）']);
  assert.equal(app.doc.querySelector('.book .links a.honto').href, 'https://honto.jp/my/shelf.html');
  assert.deepEqual(app.all('.store-chip').map((b) => b.textContent.trim()), ['すべて', 'Kindle 2', 'honto 1']);
});

test('recently opened books get their own row while browsing, and it hides while searching', async () => {
  const app = await openApp();
  const recent = JSON.stringify({
    format: 'hondana-import', version: 1, store: 'kindle', order: 'recent',
    items: [{ asin: 'B000000002', title: '最近の本' }, { asin: 'B000000001', title: '前の本' }],
  });
  await app.collect('kindle', recent);
  assert.deepEqual(app.all('.recent-row .book .title').map((el) => el.textContent.trim()), ['最近の本', '前の本']);
  await app.input('input[type=search]', '前');
  assert.equal(app.all('.recent-row').length, 0);
});

test('a series tile says which volumes are missing', async () => {
  const app = await openApp();
  await app.collect('kindle', kindlePayload(['1', '2', '4', '5'].map((n) => ({ asin: `B00000000${n}`, title: `架空の冒険 ${n}`, authors: '山田' }))));
  assert.equal(app.text('.bundle .missing'), '3巻が抜けています');
});

test('the tagline names all three stores', async () => {
  const app = await openApp();
  assert.equal(app.text('.site-header .lead'), 'Kindle・楽天Kobo・hontoの本を、ひとつの本棚に。');
});

test('question marks that sit apart from what they explain say what they are about', async () => {
  const app = await openApp();
  assert.equal(app.text('.help-button[data-help="privacy"]'), '安心して使えるしくみ?');
  assert.equal(app.text('.help-button[data-help="login"]'), 'ログインについて?');
  assert.equal(app.text('.help-button[data-help="import"]'), '?');
  assert.equal(app.all('.card.import .card-head .help-button:not(.labeled)').length, 1);
});
