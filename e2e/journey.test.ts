import assert from 'node:assert/strict';
import test from 'node:test';
import type { StoreCode } from './books.ts';
import type { Args, Replies } from './fake-window.ts';
import { openApp } from './harness.ts';
import type { StorePageSetup } from './store-page.ts';
import { FakeStorePage } from './store-page.ts';
import { READERS, storeReply, TITLES } from './store-replies.ts';

const BOOK_ID = '12345678';
const LIBRARIES: Record<StoreCode, string> = {
  kindle: 'https://read.amazon.co.jp/kindle-library',
  kobo: 'https://books.rakuten.co.jp/e-book/kobo/library/',
  honto: 'https://honto.jp/my/shelf.html',
};

function answerAt(place: string, request: string, init?: RequestInit): unknown {
  const body = typeof init?.body === 'string' ? init.body : '';
  const ask = { method: init?.method ?? 'GET', url: new URL(request, place) };
  const reply = storeReply('in', { ...ask, body });
  assert.ok(reply, `ストアが答えない頼み方: ${ask.method} ${request}`);
  assert.ok(!('to' in reply));
  return 'json' in reply ? reply.json : reply.html;
}

function storePage(store: StoreCode): StorePageSetup {
  const url = LIBRARIES[store];
  const answer = (request: string, init?: RequestInit) =>
    answerAt(url, request, init);
  return { url, html: String(answer(url)), answer };
}

async function onStorePage(store: string, program: string) {
  const page = new FakeStorePage(storePage(store as StoreCode));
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
  assert.deepEqual(offered.sort(), Object.keys(LIBRARIES).sort());
});

for (const store of Object.keys(LIBRARIES) as StoreCode[]) {
  test(`${store}: pressing a book arrives at the store reader`, async () => {
    const arrived: string[] = [];
    const app = await openApp({ replies: appOnStorePages(arrived) });
    await app.read(store);
    await app.until(() => app.titles().length > 0);
    assert.deepEqual(app.titles(), TITLES);
    await app.click('.shelf .book a.open-cover');
    await app.until(() => app.all('.opening').length === 0);
    assert.deepEqual(arrived, [READERS[store]]);
  });
}
