const test = require('node:test');
const assert = require('node:assert/strict');
const { JSDOM } = require('jsdom');
const { hondanaCollectHonto, HONDANA_HONTO_SPEC } = require('./honto.js');

const SERIES = 'C-XYZ-1-2-3A';
const cover = (id) => `https://img.honto.jp/item/1/133/180/${id}_1.jpg`;

function listPage(rows, { total, last }) {
  const html = rows
    .map(
      (row, i) => `<div>
        <p class="stCover"><a id="dy_030_prdImgFlId[${i}]" href="${row.href}"><img src="${row.cover || ''}"></a></p>
        <h2><a id="dy_030_prdNm[${i}]" href="${row.href}">${row.title}</a></h2>
        <ul>${(row.authors || []).map((name) => `<li><a id="dy_030_athrNm[${i}]">${name}</a></li>`).join('')}</ul>
      </div>`,
    )
    .join('');
  return `<p>検索結果 <b>${total}</b> 件中\n <b>1</b> 件～ <b>${last}</b> 件を表示</p>${html}`;
}

function seriesPage(volumes, { total, last }) {
  const html = volumes
    .map(
      (volume, i) => `<div id="myShelfModalTooltip${i}">
        <picture><img src="https://img.honto.jp/item/2/45/60/${volume.id}_1.jpg"></picture>
        <p class="my-shelf-series-box__title">${volume.title}</p>
        ${volume.owned ? '' : '<span class="my-shelf-status-icon">未購入</span>'}
        <a>レビューを書く</a></div>`,
    )
    .join('');
  return `<p>${total} 件中 1 件～ ${last} 件を表示</p>${html}`;
}

function fakeEnv(reply, landed = (url) => url.pathname) {
  const fetched = [];
  const env = {
    hostname: 'honto.jp',
    fetchPage: async (path) => {
      fetched.push(path);
      const url = new URL(path, 'https://honto.jp');
      return { path: landed(url), document: new JSDOM(`<!DOCTYPE html>${reply(url)}`).window.document };
    },
  };
  return { env, fetched };
}

const single = (id, title, authors) => ({ href: `https://honto.jp/ebook/pd_${id}.html`, title, authors, cover: cover(id) });
const series = { href: `https://honto.jp/ebook/pd-series_${SERIES}.html`, title: '架空の漫画', authors: ['山田 太郎'], cover: cover('111') };

test('reads single books from the electronic shelf as a list, whatever view the user has open', async () => {
  const { env, fetched } = fakeEnv(() => listPage([single('12345678', '架空の本', ['山田 太郎', '佐藤 花子'])], { total: 1, last: 1 }));
  const payload = await hondanaCollectHonto(env);
  assert.equal(payload.format, 'hondana-import');
  assert.equal(payload.store, 'honto');
  assert.deepEqual(payload.items, [{ id: '12345678', title: '架空の本', authors: ['山田 太郎', '佐藤 花子'], coverUrl: cover('12345678') }]);
  assert.deepEqual(fetched, ['/my/shelf.html?icl=2&dsptp=2&dspno=50&pgno=1']);
});

test('reads every list page and stops by the count, because honto repeats page one after the end', async () => {
  const { env, fetched } = fakeEnv((url) =>
    url.searchParams.get('pgno') === '2'
      ? listPage([single('2', '二冊目')], { total: '1,002', last: '1,002' })
      : listPage([single('1', '一冊目')], { total: '1,002', last: '50' }),
  );
  const payload = await hondanaCollectHonto(env);
  assert.deepEqual(payload.items.map((item) => item.title), ['一冊目', '二冊目']);
  assert.equal(fetched.length, 2);
});

test('opens a series row into the volumes the user owns, across its pages', async () => {
  const { env, fetched } = fakeEnv((url) => {
    if (url.pathname === '/my/shelf.html') {
      return listPage([series], { total: 1, last: 1 });
    }
    return url.searchParams.get('pgno') === '2'
      ? seriesPage([{ id: '26', title: '架空の漫画　26巻', owned: true }], { total: 26, last: 26 })
      : seriesPage([{ id: '1', title: '架空の漫画　1巻', owned: true }, { id: '2', title: '架空の漫画　2巻', owned: false }], { total: 26, last: 25 });
  });
  const payload = await hondanaCollectHonto(env);
  assert.deepEqual(payload.items, [
    { id: '1', title: '架空の漫画 1巻', authors: ['山田 太郎'], coverUrl: 'https://img.honto.jp/item/2/180/250/1_1.jpg' },
    { id: '26', title: '架空の漫画 26巻', authors: ['山田 太郎'], coverUrl: 'https://img.honto.jp/item/2/180/250/26_1.jpg' },
  ]);
  assert.deepEqual(fetched.slice(1), [
    `/my/shelf/series.html?srsid=${SERIES}&srt=0&pgno=1`,
    `/my/shelf/series.html?srsid=${SERIES}&srt=0&pgno=2`,
  ]);
});

test('fails instead of dropping a series whose volumes cannot be read', async () => {
  const { env } = fakeEnv((url) => (url.pathname === '/my/shelf.html' ? listPage([series], { total: 1, last: 1 }) : '<p>混雑しています</p>'));
  await assert.rejects(hondanaCollectHonto(env), /架空の漫画/);
});

test('fails instead of dropping the rest when a list page cannot be read', async () => {
  const { env } = fakeEnv((url) => (url.searchParams.get('pgno') === '2' ? '<p>混雑しています</p>' : listPage([single('1', '一冊目')], { total: 2, last: 1 })));
  await assert.rejects(hondanaCollectHonto(env), /途中/);
});

test('a row with an unknown link is passed on without an id so the app counts it as skipped', async () => {
  const { env } = fakeEnv(() => listPage([{ href: 'https://honto.jp/other', title: '形の違う本' }], { total: 1, last: 1 }));
  const payload = await hondanaCollectHonto(env);
  assert.deepEqual(payload.items, [{ id: null, title: '形の違う本', authors: [], coverUrl: null }]);
});

test('being sent to the sign-in page is told to the app', async () => {
  const { env, fetched } = fakeEnv(() => '<form>会員ID</form>', () => '/reg/login.html');
  assert.deepEqual(await hondanaCollectHonto(env), { loginNeeded: true });
  assert.equal(fetched.length, 1);
});

test('a page without a shelf gives no books', async () => {
  const { env, fetched } = fakeEnv(() => '<p>お知らせ</p>');
  assert.deepEqual((await hondanaCollectHonto(env)).items, []);
  assert.equal(fetched.length, 1);
});

test('works only on honto, and says to sign in when no book is found', () => {
  assert.equal(HONDANA_HONTO_SPEC.isLibraryPage({ hostname: 'honto.jp' }), true);
  assert.equal(HONDANA_HONTO_SPEC.isLibraryPage({ hostname: 'evil.example' }), false);
  assert.match(HONDANA_HONTO_SPEC.emptyPageMessage, /ログイン/);
});
