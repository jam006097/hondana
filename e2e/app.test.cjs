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
  const box = app.doc.querySelector('input.persist');
  box.checked = true;
  box.dispatchEvent(new app.window.Event('change', { bubbles: true }));
  await new Promise((r) => app.window.setTimeout(r, 0));
  assert.equal(app.window.localStorage.getItem('hondana.persist'), '1');
  assert.match(app.window.localStorage.getItem('hondana.library.v1'), /B000000001/);
  box.checked = false;
  box.dispatchEvent(new app.window.Event('change', { bubbles: true }));
  await new Promise((r) => app.window.setTimeout(r, 0));
  assert.equal(app.window.localStorage.length, 0);
});

test('restores the shelf saved on the device', async () => {
  const first = await openApp();
  await first.post(KINDLE, twoKindleBooks);
  const box = first.doc.querySelector('input.persist');
  box.checked = true;
  box.dispatchEvent(new first.window.Event('change', { bubbles: true }));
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
  assert.equal(app.all('.book').length, 0);
  assert.equal(app.text('.notice'), '本棚を空にしました');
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
