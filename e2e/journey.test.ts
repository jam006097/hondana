import assert from 'node:assert/strict';
import test from 'node:test';
import type { StoreCode } from './books.ts';
import type { Args, Replies } from './fake-window.ts';
import { openApp } from './harness.ts';
import type { StorePageSetup } from './store-page.ts';
import { FakeStorePage } from './store-page.ts';

interface Journey extends StorePageSetup {
  reader: RegExp;
}

const BOOK_ID = '12345678';
const KINDLE_READER = 'https://read.amazon.co.jp/?asin=B000000001';
const KOBO_READER = 'https://readnow.kobo.com/book';
const HONTO_READER = 'https://bs.web-viewer.honto.jp/viewer/';
const TITLE = '架空の本';

const HONTO_SHELF = `<script>Honto.Common.Ajax.blockData["a1"] =
  {"blockId":11111111,"className":"MemDisplayMyBookShelfListPc"};</script>
  <p>1 件中 1 件～ 1 件を表示</p>
  <a id="dy_030_prdNm[0]"
    href="https://honto.jp/ebook/pd_${BOOK_ID}.html">${TITLE}</a>`;

const KINDLE_LIST = {
  itemsList: [
    { asin: 'B000000001', title: TITLE, webReaderUrl: KINDLE_READER },
  ],
};
const KOBO_LIST = {
  items: [{ productId: BOOK_ID, title: TITLE }],
  meta: { endNum: 1, sumCount: 1 },
};
const KOBO_LINK = { resultCode: '00', url: KOBO_READER };

const JOURNEYS: Record<StoreCode, Journey> = {
  kindle: {
    url: 'https://read.amazon.co.jp/kindle-library',
    reader: /^https:\/\/read\.amazon\.co\.jp\/.*B000000001$/,
    answer: () => KINDLE_LIST,
  },
  kobo: {
    url: 'https://books.rakuten.co.jp/e-book/kobo/library/',
    reader: /^https:\/\/readnow\.kobo\.com\//,
    answer: (request) => ({
      result: request.endsWith('webreaderAuthLink') ? KOBO_LINK : KOBO_LIST,
    }),
  },
  honto: {
    url: 'https://honto.jp/my/shelf.html',
    html: HONTO_SHELF,
    reader: /^https:\/\/bs\.web-viewer\.honto\.jp\//,
    answer: (request) =>
      request === '/view_interface.php'
        ? JSON.stringify({ url: HONTO_READER })
        : HONTO_SHELF,
  },
};

async function onStorePage(store: string, program: string) {
  const page = new FakeStorePage(JOURNEYS[store as StoreCode]);
  page.run(program);
  return { probe: await page.settled(), link: page.arrived[0] };
}

async function readShelf({ store }: Args): Promise<string> {
  const { probe } = await onStorePage(store, store);
  assert.equal(probe.state, 'done');
  return probe.payload;
}

function appOnStorePages(arrived: string[]): Replies {
  return {
    collect_from_store: readShelf,
    open_kindle_book: ({ url }) => void arrived.push(url),
    open_store_page: ({ url }) => void arrived.push(`outside: ${url}`),
    open_in_reader: async ({ store, id }) => {
      assert.equal(id, BOOK_ID);
      const { link, probe } = await onStorePage(store, `${store}-reader`);
      assert.ok(link, JSON.stringify(probe));
      arrived.push(link);
    },
  };
}

test('every store has a journey from its shelf to its reader', async () => {
  const app = await openApp();
  const offered = app.attributes('button.store-collect', 'data-store');
  assert.deepEqual(offered.sort(), Object.keys(JOURNEYS).sort());
});

for (const store of Object.keys(JOURNEYS) as StoreCode[]) {
  test(`${store}: pressing a book arrives at the store reader`, async () => {
    const arrived: string[] = [];
    const app = await openApp({ replies: appOnStorePages(arrived) });
    await app.read(store);
    await app.pause(10);
    assert.deepEqual(app.titles(), [TITLE]);
    await app.click('.shelf .book a.open-cover');
    await app.pause(10);
    assert.equal(arrived.length, 1, app.text('.opening .notice'));
    assert.match(arrived[0] ?? '', JOURNEYS[store].reader);
    assert.equal(app.all('.opening').length, 0);
  });
}
