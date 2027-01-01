import assert from 'node:assert/strict';
import test from 'node:test';
import { fieldOf } from '../store-scripts/shared/testing.ts';
import type { StorePageSetup } from './store-page.ts';
import { FakeStorePage, SENT_TO_SIGN_IN } from './store-page.ts';

const KINDLE_PAGE = {
  url: 'https://read.amazon.co.jp/kindle-library',
  answer: () => ({ itemsList: [{ asin: 'B000000001', title: '架空の本' }] }),
};

const KOBO_SIGNED_OUT = { result: { items: null, resultStatus: '01' } };

const koboList = (productId: string, title: string, endNum: number) => ({
  result: { items: [{ productId, title }], meta: { endNum, sumCount: 2 } },
});

const hontoList = (page: string) =>
  `<p>2 件中 ${page} 件～ ${page} 件を表示</p>
   <a id="dy_030_prdNm[0]"
     href="https://honto.jp/ebook/pd_${page}.html">架空の本 ${page}</a>`;

async function collected(setup: StorePageSetup, program: string) {
  const page = new FakeStorePage(setup);
  page.run(program);
  const result = await page.settled();
  assert.equal(result.state, 'done');
  const { items } = JSON.parse(result.payload) as { items: object[] };
  return { items, fetched: page.fetched };
}

test('before collecting starts, the probe finds nothing', () => {
  assert.equal(new FakeStorePage(KINDLE_PAGE).probe(), null);
});

test('a page tells its own origin and whether it has loaded', () => {
  const page = new FakeStorePage(KINDLE_PAGE);
  const ready = page.window.document.readyState;
  const origin = 'https://read.amazon.co.jp';
  assert.deepEqual(page.state(), { origin, ready });
});

test('the injected kindle collector reads the library', async () => {
  const { items, fetched } = await collected(KINDLE_PAGE, 'kindle');
  assert.deepEqual(fieldOf(items, 'title'), ['架空の本']);
  assert.equal(fetched.length, 1);
  assert.ok(fetched[0]?.startsWith('/kindle-library/search?'));
});

test('the collector leaves only its two names on the page', async () => {
  const page = new FakeStorePage(KINDLE_PAGE);
  const before = new Set(Object.keys(page.window));
  page.run('kindle');
  await page.settled();
  const added = Object.keys(page.window).filter((key) => !before.has(key));
  const names = ['__hondanaDesktopProbe', '__hondanaDesktopResult'];
  assert.deepEqual(added.sort(), names);
});

test('the injected kobo collector pages through the library', async () => {
  const answer = (request: string) =>
    request.includes('pn=1')
      ? koboList('abc123', '一冊目', 1)
      : koboList('def456', '二冊目', 2);
  const url = 'https://books.rakuten.co.jp/e-book/kobo/library/';
  const { items, fetched } = await collected({ url, answer }, 'kobo');
  assert.deepEqual(fieldOf(items, 'title'), ['一冊目', '二冊目']);
  assert.equal(fetched.length, 2);
});

test('the injected honto collector works from any honto page', async () => {
  const answer = (request: string) =>
    hontoList(request.endsWith('pgno=2') ? '2' : '1');
  const setup = { url: 'https://honto.jp/my.html', answer };
  const { items, fetched } = await collected(setup, 'honto');
  assert.deepEqual(fieldOf(items, 'id'), ['1', '2']);
  assert.ok(fetched.every((path) => path.startsWith('/my/shelf.html?')));
});

test('the injected look tells whether a page is drawn', () => {
  const url = 'https://viewer.example/book/7';
  const html = '<canvas width="800" height="1200"></canvas>';
  const page = new FakeStorePage({ url, html, answer: () => null });
  assert.deepEqual(JSON.parse(page.look()), {
    origin: 'https://viewer.example',
    path: '/book',
    ready: page.window.document.readyState,
    drawn: 1,
    text: 0,
  });
});

for (const [store, url, answer] of [
  ['kindle', 'https://read.amazon.co.jp/landing', SENT_TO_SIGN_IN],
  ['kobo', 'https://books.rakuten.co.jp/e-book/kobo/library/', KOBO_SIGNED_OUT],
] as const) {
  test(`${store}: signed out, the collector asks to log in`, async () => {
    const page = new FakeStorePage({ url, answer: () => answer });
    page.run(store);
    assert.deepEqual(await page.settled(), { state: 'login' });
    assert.equal(page.fetched.length, 1);
  });
}

test('on the sign-in page the collector sends nothing', async () => {
  const url = 'https://www.amazon.co.jp/ap/signin';
  const page = new FakeStorePage({ url, answer: () => ({}) });
  page.run('kindle');
  assert.equal((await page.settled()).state, 'failed');
  assert.equal(page.fetched.length, 0);
});
