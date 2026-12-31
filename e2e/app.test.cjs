const test = require('node:test');
const assert = require('node:assert/strict');
const { openApp, kindlePayload, koboPayload, APP_ORIGIN } = require('./harness.cjs');

const KINDLE = 'https://read.amazon.co.jp';
const KOBO = 'https://books.rakuten.co.jp';

const twoKindleBooks = kindlePayload([
  { asin: 'B000000001', title: 'リファクタリング', authors: 'Martin Fowler', percentageRead: 30, productUrl: 'https://m.media-amazon.com/a.jpg' },
  { asin: 'B000000002', title: 'テスト駆動開発', authors: 'Kent Beck' },
]);

test('starts empty and explains what is stored', async () => {
  const app = await openApp();
  assert.equal(app.text('h1'), '電子書籍まとめ本棚');
  assert.equal(app.text('.counts'), '表示 0冊');
  assert.equal(app.all('.book').length, 0);
  assert.match(app.text('.site-footer'), /ログイン情報は預かりません/);
  assert.equal(app.window.localStorage.length, 0);
});

test('shows books sent from the Kindle library page with links to the store', async () => {
  const app = await openApp({ hash: '/#import' });
  assert.match(app.text('.notice'), /待っています/);
  await app.post(KINDLE, twoKindleBooks);
  assert.equal(app.text('.notice'), 'Kindleから2冊を取り込みました');
  assert.deepEqual(app.titles(), ['テスト駆動開発', 'リファクタリング']);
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
  assert.deepEqual(app.all('.cover-blank').map((el) => el.textContent.trim()), ['テスト駆動開発']);
});

test('merges the same book from both stores into one card', async () => {
  const app = await openApp();
  await app.post(KINDLE, kindlePayload([{ asin: 'B000000002', title: 'テスト駆動開発', authors: 'Kent Beck' }]));
  await app.post(KOBO, koboPayload([{ id: 'k1', title: 'テスト駆動開発', authors: ['Ｋｅｎｔ Ｂｅｃｋ'], url: 'https://books.rakuten.co.jp/rk/k1/' }]));
  assert.equal(app.all('.book').length, 1);
  assert.deepEqual(app.all('.book .links a').map((a) => a.getAttribute('aria-label')), ['Kindleで開く', '楽天Koboで開く']);
  assert.equal(app.text('.counts'), 'Kindle 1冊・楽天Kobo 1冊・表示 1冊');
});

test('ignores messages from other sites', async () => {
  const app = await openApp();
  await app.post('https://evil.example', twoKindleBooks);
  assert.equal(app.all('.book').length, 0);
  assert.match(app.text('.notice'), /以外から届いたデータは受け取りません/);
});

test('ignores a Kindle payload sent from the Kobo origin', async () => {
  const app = await openApp();
  await app.post(KOBO, twoKindleBooks);
  assert.equal(app.all('.book').length, 0);
  assert.match(app.text('.notice'), /一致しません/);
});

test('never renders links that are not https store pages', async () => {
  const app = await openApp();
  await app.post(KOBO, koboPayload([
    { id: 'a', title: '危ない本', url: 'javascript:alert(1)' },
    { id: 'b', title: '普通の本', url: 'https://books.rakuten.co.jp/rk/b/', coverUrl: 'https://evil.example/x.jpg' },
  ]));
  assert.deepEqual(app.titles(), ['危ない本', '普通の本']);
  app.all('.book .links a').forEach((a) => assert.equal(a.href, 'https://books.rakuten.co.jp/e-book/kobo/library/'));
  assert.equal(app.all('img.cover').length, 0);
  const scriptLinks = app.all('a').filter((a) => (a.getAttribute('href') || '').startsWith('javascript:'));
  assert.ok(scriptLinks.length > 0);
  assert.ok(scriptLinks.every((a) => a.classList.contains('bookmarklet')));
});

test('pasting a list is not shown to ordinary users', async () => {
  const app = await openApp();
  assert.equal(app.all('textarea, input[type=file], .paste-import').length, 0);
  assert.equal(app.doc.body.textContent.includes('貼り付け'), false);
});

test('imports a pasted list', async () => {
  const app = await openApp({ hash: '/#developer' });
  await app.input('textarea', twoKindleBooks);
  await app.click('button.paste-import');
  assert.equal(app.all('.book').length, 2);
  assert.equal(app.doc.querySelector('textarea').value, '');
});

test('reports a broken pasted list without changing the shelf', async () => {
  const app = await openApp({ hash: '/#developer' });
  await app.input('textarea', '{broken');
  await app.click('button.paste-import');
  assert.equal(app.text('.notice'), 'JSONとして読めませんでした');
  assert.equal(app.all('.book').length, 0);
});

test('searches, sorts and filters', async () => {
  const app = await openApp();
  await app.post(KINDLE, twoKindleBooks);
  await app.post(KOBO, koboPayload([{ id: 'k9', title: 'Clean Architecture', authors: ['Robert C. Martin'], url: 'https://books.rakuten.co.jp/rk/k9/' }]));
  await app.input('input[type=search]', 'ＣＬＥＡＮ');
  assert.deepEqual(app.titles(), ['Clean Architecture']);
  await app.input('input[type=search]', '');
  await app.choose('select.sort', 'author');
  assert.deepEqual(app.titles(), ['テスト駆動開発', 'リファクタリング', 'Clean Architecture']);
  await app.click('.store-chip[data-store="kobo"]');
  assert.deepEqual(app.titles(), ['Clean Architecture']);
  assert.equal(app.text('.counts'), 'Kindle 2冊・楽天Kobo 1冊・表示 1冊');
});

test('stores nothing on the device until the user opts in', async () => {
  const app = await openApp();
  await app.post(KINDLE, twoKindleBooks);
  assert.equal(app.window.localStorage.length, 0);
  await app.check('input.persist', true);
  assert.equal(app.window.localStorage.getItem('hondana.persist'), '1');
  assert.match(app.window.localStorage.getItem('hondana.library.v1'), /B000000001/);
  await app.check('input.persist', false);
  assert.equal(app.window.localStorage.length, 0);
});

test('restores the shelf saved on the device', async () => {
  const first = await openApp();
  await first.post(KINDLE, twoKindleBooks);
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
  await app.post(KINDLE, twoKindleBooks);
  await app.click('button.danger');
  assert.equal(app.all('.book').length, 2);
  assert.equal(app.text('button.danger'), 'もう一度押すと空にします');
  await app.click('button.danger');
  assert.equal(app.all('.book').length, 0);
  assert.equal(app.text('.notice'), '本棚を空にしました');
  assert.equal(app.text('button.danger'), '本棚を空にする');
});

test('each store has a bookmarklet that carries this app origin and touches no secrets', async () => {
  const app = await openApp();
  const links = app.all('a.bookmarklet');
  assert.deepEqual(links.map((a) => a.textContent.trim()), ['Kindleの本棚を取り込む', '楽天Koboの本棚を取り込む', 'hontoの本棚を取り込む']);
  const programs = links.map((a) => decodeURIComponent(a.getAttribute('href').slice('javascript:'.length)));
  assert.ok(programs[0].includes(`hondanaRunKindle(${JSON.stringify(APP_ORIGIN)}, hondanaBrowserEnv());`));
  assert.ok(programs[1].includes(`hondanaRunKobo(${JSON.stringify(APP_ORIGIN)}, hondanaBrowserEnv());`));
  assert.ok(programs[2].includes(`hondanaRunHonto(${JSON.stringify(APP_ORIGIN)}, hondanaBrowserEnv());`));
  programs.forEach((program) => {
    assert.ok(!/cookie|localStorage|password/i.test(program));
  });
});

test('no longer says Kobo is not ready', async () => {
  const app = await openApp();
  assert.doesNotMatch(app.doc.body.textContent, /準備中/);
});

test('the web version says the saved shelf lives in this browser', async () => {
  const app = await openApp();
  assert.equal(app.text('label:has(input.persist)'), 'この端末に保存する（オフならタブを閉じると消えます）');
  assert.equal(app.doc.querySelector('input.persist').checked, false);
});

test('imports a list from a file', async () => {
  const app = await openApp({ hash: '/#developer' });
  await app.chooseFile('input[type=file]', 'kindle.json', twoKindleBooks);
  assert.equal(app.text('.notice'), 'Kindleから2冊を取り込みました');
  assert.equal(app.all('.book').length, 2);
});

test('a saved shelf that was changed to point elsewhere is not shown', async () => {
  const first = await openApp();
  await first.post(KINDLE, twoKindleBooks);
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
  await first.post(KINDLE, twoKindleBooks);
  await first.check('input.persist', true);
  const before = await openApp({ storage: { 'hondana.persist': '1', 'hondana.library.v1': first.window.localStorage.getItem('hondana.library.v1') } });
  assert.equal(before.all('.book').length, 2);
  await first.click('button.danger');
  await first.click('button.danger');
  const second = await openApp({ storage: { 'hondana.persist': '1', 'hondana.library.v1': first.window.localStorage.getItem('hondana.library.v1') } });
  assert.equal(second.all('.book').length, 0);
});

test('an empty shelf shows the steps and says how to fill it', async () => {
  const app = await openApp();
  assert.equal(app.text('.empty'), 'まだ本がありません。上の手順でストアの本棚を取り込むと、ここに並びます。');
  assert.equal(app.doc.querySelector('ol.steps').closest('details.how-to').open, true);
});

test('once books are on the shelf the steps fold away', async () => {
  const app = await openApp();
  await app.post(KINDLE, twoKindleBooks);
  assert.equal(app.all('.empty').length, 0);
  const howTo = app.doc.querySelector('ol.steps').closest('details.how-to');
  assert.ok(howTo);
  assert.equal(howTo.open, false);
  assert.equal(app.text('details.how-to summary'), '取り込み方');
});

test('a search with no match says so', async () => {
  const app = await openApp();
  await app.post(KINDLE, twoKindleBooks);
  await app.input('input[type=search]', '存在しない本');
  assert.equal(app.text('.empty'), '条件に合う本がありません。検索語や絞り込みを変えてください。');
});

test('errors are shown differently from good news', async () => {
  const app = await openApp();
  await app.post('https://evil.example', twoKindleBooks);
  assert.ok(app.doc.querySelector('.notice').classList.contains('notice-error'));
  await app.post(KINDLE, twoKindleBooks);
  assert.equal(app.doc.querySelector('.notice').classList.contains('notice-error'), false);
});

test('the search and the menus are named for screen readers', async () => {
  const app = await openApp();
  assert.equal(app.doc.querySelector('input[type=search]').getAttribute('aria-label'), '書名・著者で探す');
  assert.equal(app.doc.querySelector('select.sort').getAttribute('aria-label'), '並べ替え');
  assert.equal(app.doc.querySelector('.segmented').getAttribute('aria-label'), 'ストアで絞り込む');
  assert.equal(app.doc.querySelector('select.grouping').getAttribute('aria-label'), 'まとめ方');
});

test('a list refused from another site is still accepted when the store sends the same list', async () => {
  const app = await openApp();
  await app.post('https://evil.example', twoKindleBooks);
  await app.post(KINDLE, twoKindleBooks);
  assert.equal(app.all('.book').length, 2);
});

test('the same list sent again by the bookmarklet is imported once', async () => {
  const app = await openApp();
  await app.post(KINDLE, twoKindleBooks);
  await app.click('button.danger');
  await app.click('button.danger');
  await app.post(KINDLE, twoKindleBooks);
  assert.equal(app.all('.book').length, 0);
});

test('the web version never asks about app updates', async () => {
  const app = await openApp();
  assert.equal(app.all('.update').length, 0);
});

const seriesBooks = kindlePayload([
  { asin: 'B000000010', title: '架空の冒険（１０） (架空コミックス)', authors: '山田', readerUrl: 'https://read.amazon.co.jp/kindle-library/manga-wr/B000000010' },
  { asin: 'B000000002', title: '架空の冒険（２） (架空コミックス)', authors: '山田', productUrl: 'https://m.media-amazon.com/2.jpg' },
  { asin: 'B000000003', title: '山田の随筆', authors: '山田' },
  { asin: 'B000000004', title: '別の本', authors: '佐藤' },
]);

test('books of one series from both stores become one tile', async () => {
  const app = await openApp();
  await app.post(KINDLE, kindlePayload([
    { asin: 'B000000018', title: '架空不動産（１８） (架空コミックス) (Japanese Edition)', authors: ['山田:佐藤:'] },
    { asin: 'B000000002', title: '架空不動産（２） (架空コミックス) (Japanese Edition)', authors: ['山田:佐藤:'] },
  ]));
  await app.post(KOBO, koboPayload([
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
  await app.post(KINDLE, seriesBooks);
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
  await app.post(KINDLE, seriesBooks);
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
  await app.post(KINDLE, seriesBooks);
  await app.click('.bundle-open');
  const hrefs = app.all('.series .links a').map((a) => a.href);
  assert.deepEqual(hrefs, ['https://read.amazon.co.jp/?asin=B000000002', 'https://read.amazon.co.jp/kindle-library/manga-wr/B000000010']);
});

test('the grouping can be switched to authors or turned off', async () => {
  const app = await openApp();
  await app.post(KINDLE, seriesBooks);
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
  await app.post(KINDLE, seriesBooks);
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
  await app.post(KINDLE, seriesBooks);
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
  assert.match(app.text('.help-bubble'), /ブラウザ/);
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
  await app.post(KINDLE, twoKindleBooks);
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
  await app.post(KINDLE, recent);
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
  await app.post('https://honto.jp', JSON.stringify({
    format: 'hondana-import',
    version: 1,
    store: 'honto',
    items: [{ id: '12345678', title: 'テスト駆動開発', authors: 'Kent Beck', coverUrl: 'https://image.honto.jp/item/1/x.jpg' }],
  }));
  await app.post(KINDLE, twoKindleBooks);
  assert.equal(app.text('.counts'), 'Kindle 2冊・honto 1冊・表示 2冊');
  assert.deepEqual(app.all('.book .links a').map((a) => a.getAttribute('aria-label')), ['Kindleで開く', 'hontoで開く', 'Kindleで開く（30%）']);
  assert.equal(app.doc.querySelector('.book .links a.honto').href, 'https://honto.jp/my.html');
  assert.deepEqual(app.all('.store-chip').map((b) => b.textContent.trim()), ['すべて', 'Kindle 2', 'honto 1']);
});

test('recently opened books get their own row while browsing, and it hides while searching', async () => {
  const app = await openApp();
  const recent = JSON.stringify({
    format: 'hondana-import', version: 1, store: 'kindle', order: 'recent',
    items: [{ asin: 'B000000002', title: '最近の本' }, { asin: 'B000000001', title: '前の本' }],
  });
  await app.post(KINDLE, recent);
  assert.deepEqual(app.all('.recent-row .book .title').map((el) => el.textContent.trim()), ['最近の本', '前の本']);
  await app.input('input[type=search]', '前');
  assert.equal(app.all('.recent-row').length, 0);
});

test('a series tile says which volumes are missing', async () => {
  const app = await openApp();
  await app.post(KINDLE, kindlePayload(['1', '2', '4', '5'].map((n) => ({ asin: `B00000000${n}`, title: `架空の冒険 ${n}`, authors: '山田' }))));
  assert.equal(app.text('.bundle .missing'), '3巻が抜けています');
});
