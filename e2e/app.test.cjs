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
  assert.equal(app.text('h1'), 'まとめ本棚');
  assert.equal(app.text('.counts'), 'Kindle 0冊・楽天Kobo 0冊・表示 0冊');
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
  assert.deepEqual(links.map((a) => a.textContent.trim()), ['Kindleで開く', 'Kindleで開く（30%）']);
  links.forEach((a) => {
    assert.match(a.href, /^https:\/\/www\.amazon\.co\.jp\/dp\/B00000000[12]$/);
    assert.equal(a.rel, 'noopener noreferrer');
    assert.equal(a.target, '_blank');
  });
  assert.equal(app.all('img.cover')[0].getAttribute('src'), 'https://m.media-amazon.com/a.jpg');
});

test('merges the same book from both stores into one card', async () => {
  const app = await openApp();
  await app.post(KINDLE, kindlePayload([{ asin: 'B000000002', title: 'テスト駆動開発', authors: 'Kent Beck' }]));
  await app.post(KOBO, koboPayload([{ id: 'k1', title: 'テスト駆動開発', authors: ['Ｋｅｎｔ Ｂｅｃｋ'], url: 'https://books.rakuten.co.jp/rk/k1/' }]));
  assert.equal(app.all('.book').length, 1);
  assert.deepEqual(app.all('.book .links a').map((a) => a.textContent.trim()), ['Kindleで開く', '楽天Koboで開く']);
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
  assert.deepEqual(app.titles(), ['普通の本']);
  assert.equal(app.all('img.cover').length, 0);
  assert.match(app.text('.notice'), /読めなかった1件は飛ばしました/);
  const scriptLinks = app.all('a').filter((a) => (a.getAttribute('href') || '').startsWith('javascript:'));
  assert.ok(scriptLinks.length > 0);
  assert.ok(scriptLinks.every((a) => a.classList.contains('bookmarklet')));
});

test('imports a pasted list', async () => {
  const app = await openApp();
  await app.input('textarea', twoKindleBooks);
  await app.click('button.paste-import');
  assert.equal(app.all('.book').length, 2);
  assert.equal(app.doc.querySelector('textarea').value, '');
});

test('reports a broken pasted list without changing the shelf', async () => {
  const app = await openApp();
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
  await app.choose('select.store', 'kobo');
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
  assert.deepEqual(links.map((a) => a.textContent.trim()), ['Kindleの本棚を取り込む', '楽天Koboの本棚を取り込む']);
  const programs = links.map((a) => decodeURIComponent(a.getAttribute('href').slice('javascript:'.length)));
  assert.ok(programs[0].includes(`hondanaRunKindle(${JSON.stringify(APP_ORIGIN)}, hondanaBrowserEnv());`));
  assert.ok(programs[1].includes(`hondanaRunKobo(${JSON.stringify(APP_ORIGIN)}, hondanaBrowserEnv());`));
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
  const app = await openApp();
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
  const saved = original.replaceAll('https://www.amazon.co.jp/dp/', 'https://evil.example/dp/');
  assert.notEqual(saved, original);
  const second = await openApp({ storage: { 'hondana.persist': '1', 'hondana.library.v1': saved } });
  assert.equal(second.all('.book').length, 0);
  assert.equal(second.all('a[href^="https://evil.example"]').length, 0);
});

test('a broken saved shelf starts empty instead of failing', async () => {
  const app = await openApp({ storage: { 'hondana.persist': '1', 'hondana.library.v1': '{broken' } });
  assert.equal(app.text('h1'), 'まとめ本棚');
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

test('the search and the two menus are named for screen readers', async () => {
  const app = await openApp();
  assert.equal(app.doc.querySelector('input[type=search]').getAttribute('aria-label'), '書名・著者で探す');
  assert.equal(app.doc.querySelector('select.sort').getAttribute('aria-label'), '並べ替え');
  assert.equal(app.doc.querySelector('select.store').getAttribute('aria-label'), 'ストアで絞り込む');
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
