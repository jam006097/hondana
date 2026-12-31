const test = require('node:test');
const assert = require('node:assert/strict');
const { JSDOM } = require('jsdom');
const { hondanaCollectHonto, hondanaRunHonto } = require('./honto.js');

function shelfPage(rows) {
  const html = rows
    .map(
      (row, i) => `<li class="item">
        <a href="https://honto.jp/ebook/pd_${row.id}.html"><img src="${row.cover || ''}" alt=""></a>
        <a href="https://honto.jp/ebook/pd_${row.id}.html" id="dy_030_prdNm[${i}]">${row.title}</a>
        <span id="dy_030_athrNm[${i}]">${row.author || ''}</span>
      </li>`,
    )
    .join('');
  return new JSDOM(`<!DOCTYPE html><ul>${html}</ul>`).window.document;
}

function fakeEnv(document, overrides) {
  const calls = { posted: [], alerts: [], opened: [] };
  const env = {
    hostname: 'honto.jp',
    pathname: '/my/bookshelf.html',
    document,
    open: (url, name) => {
      calls.opened.push({ url, name });
      return { postMessage: (text, origin) => calls.posted.push({ text, origin }), close: () => calls.opened.push('closed') };
    },
    alert: (message) => calls.alerts.push(message),
    setInterval: (fn) => {
      fn();
      return 1;
    },
    clearInterval: () => {},
    ...overrides,
  };
  return { env, calls };
}

test('reads every book row on the honto bookshelf list', async () => {
  const document = shelfPage([
    { id: '12345678', title: '架空の本 1', author: '山田 太郎／佐藤 花子', cover: 'https://image.honto.jp/item/1/a.jpg' },
    { id: '87654321', title: '架空の本 2', author: '山田 太郎' },
  ]);
  const payload = await hondanaCollectHonto(fakeEnv(document).env);
  assert.equal(payload.format, 'hondana-import');
  assert.equal(payload.store, 'honto');
  assert.deepEqual(payload.items, [
    { id: '12345678', title: '架空の本 1', authors: '山田 太郎／佐藤 花子', coverUrl: 'https://image.honto.jp/item/1/a.jpg' },
    { id: '87654321', title: '架空の本 2', authors: '山田 太郎', coverUrl: null },
  ]);
});

test('a row without a product link is left out', async () => {
  const document = new JSDOM('<!DOCTYPE html><p id="dy_030_prdNm[0]">リンクのない本</p>').window.document;
  const payload = await hondanaCollectHonto(fakeEnv(document).env);
  assert.deepEqual(payload.items, []);
});

test('sends the list to the app tab from the honto bookshelf', async () => {
  const { env, calls } = fakeEnv(shelfPage([{ id: '1', title: '本' }]));
  assert.equal(await hondanaRunHonto('https://hondana.example', env), 'sent');
  assert.equal(calls.posted[0].origin, 'https://hondana.example');
  assert.equal(JSON.parse(calls.posted[0].text).items.length, 1);
});

test('does nothing outside honto', async () => {
  const { env, calls } = fakeEnv(shelfPage([]), { hostname: 'evil.example' });
  assert.equal(await hondanaRunHonto('https://hondana.example', env), 'wrong-page');
  assert.match(calls.alerts[0], /honto/);
});

test('when no book is on the page, says to open the bookshelf in list view', async () => {
  const { env, calls } = fakeEnv(shelfPage([]));
  assert.equal(await hondanaRunHonto('https://hondana.example', env), 'empty');
  assert.match(calls.alerts[0], /一覧表示/);
  assert.equal(calls.posted.length, 0);
});
