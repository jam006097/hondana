const test = require('node:test');
const assert = require('node:assert/strict');
const { JSDOM } = require('jsdom');
const { hondanaCollectHonto, HONDANA_HONTO_SPEC } = require('./honto.js');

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

function fakeEnv(document) {
  return { env: { hostname: 'honto.jp', pathname: '/my/bookshelf.html', document } };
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


test('works only on honto, and says to use the list view when no book is found', () => {
  assert.equal(HONDANA_HONTO_SPEC.isLibraryPage({ hostname: 'honto.jp' }), true);
  assert.equal(HONDANA_HONTO_SPEC.isLibraryPage({ hostname: 'evil.example' }), false);
  assert.match(HONDANA_HONTO_SPEC.emptyPageMessage, /一覧表示/);
});
