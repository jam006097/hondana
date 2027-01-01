import assert from 'node:assert/strict';
import test from 'node:test';
import { JSDOM } from 'jsdom';
import type { ProbeSlot, StoreSpec } from '../shared/desktop.ts';
import {
  collectForDesktop,
  desktopProbe,
  installProbe,
} from '../shared/desktop.ts';
import { hontoSpec } from '../stores/honto/shelf.ts';
import { kindleSpec } from '../stores/kindle/shelf.ts';
import { koboSpec } from '../stores/kobo/shelf.ts';
import { LoginNeeded } from '../shared/page.ts';

const KINDLE = { hostname: 'read.amazon.co.jp' };
const ONE_BOOK = { itemsList: [{ asin: 'B000000001', title: '架空の本' }] };

const NOT_THE_LIBRARY =
  'ログインしたあと、本棚のページを開いてから読み込んでください';

const mustNotFetch = () => Promise.reject(new assert.AssertionError({}));

async function probeAfter<Page>(page: Page, spec: StoreSpec<Page>) {
  const slot: ProbeSlot = {};
  await collectForDesktop(slot, page, spec);
  return slot.__hondanaDesktopResult;
}

function payloadOf(result: ProbeSlot['__hondanaDesktopResult']) {
  assert.equal(result?.state, 'done');
  return JSON.parse(result.payload) as {
    store: string;
    items: { title: string }[];
  };
}

test('nothing has been collected before the app asks', () => {
  assert.equal(desktopProbe({}), 'null');
});

test('the app can ask the page through the installed probe', () => {
  const slot: ProbeSlot = { __hondanaDesktopResult: { state: 'running' } };
  installProbe(slot);
  assert.equal(slot.__hondanaDesktopProbe?.(), '{"state":"running"}');
});

test('a collected list is left on the page for the app', async () => {
  const page = { ...KINDLE, fetchJson: () => Promise.resolve(ONE_BOOK) };
  const payload = payloadOf(await probeAfter(page, kindleSpec));
  assert.equal(payload.store, 'kindle');
  assert.deepEqual(
    payload.items.map((item) => item.title),
    ['架空の本'],
  );
});

test('the app sees that collecting is still running', async () => {
  const slot: ProbeSlot = {};
  const reply = Promise.withResolvers<unknown>();
  const page = { ...KINDLE, fetchJson: () => reply.promise };
  const collecting = collectForDesktop(slot, page, kindleSpec);
  assert.deepEqual(slot.__hondanaDesktopResult, { state: 'running' });
  reply.resolve({ itemsList: [] });
  await collecting;
  assert.equal(slot.__hondanaDesktopResult.state, 'done');
});

test('a page that is not the library asks to log in first', async () => {
  const page = { hostname: 'www.amazon.co.jp', fetchJson: mustNotFetch };
  assert.deepEqual(await probeAfter(page, kindleSpec), {
    state: 'failed',
    message: NOT_THE_LIBRARY,
  });
});

test('kobo needs its library path, not just its host', async () => {
  const host = { hostname: 'books.rakuten.co.jp', pathname: '/' };
  const page = { ...host, fetchJson: mustNotFetch };
  assert.deepEqual(await probeAfter(page, koboSpec), {
    state: 'failed',
    message: NOT_THE_LIBRARY,
  });
});

test('a failed request is reported instead of being lost', async () => {
  const fetchJson = () => Promise.reject(new Error('HTTP 401'));
  assert.deepEqual(await probeAfter({ ...KINDLE, fetchJson }, kindleSpec), {
    state: 'failed',
    message: '取り込めませんでした: HTTP 401',
  });
});

test('a login that ran out is told to the app as such', async () => {
  const fetchJson = () => Promise.reject(new LoginNeeded());
  const told = await probeAfter({ ...KINDLE, fetchJson }, kindleSpec);
  assert.deepEqual(told, { state: 'login' });
});

test('an empty kobo library is delivered as empty', async () => {
  const result = { items: [], meta: { endNum: 0, sumCount: 0 } };
  const page = {
    hostname: 'books.rakuten.co.jp',
    pathname: '/e-book/kobo/library/',
    fetchJson: () => Promise.resolve({ result }),
  };
  assert.deepEqual(payloadOf(await probeAfter(page, koboSpec)).items, []);
});

test('an honto page without rows does not empty the shelf', async () => {
  const { document } = new JSDOM('<p>お知らせ</p>').window;
  const fetched = { path: '/my/shelf.html', document };
  const page = {
    hostname: 'honto.jp',
    fetchPage: () => Promise.resolve(fetched),
  };
  const result = await probeAfter(page, hontoSpec);
  assert.equal(result?.state, 'failed');
  assert.match(result.message, /ログイン/);
});

test('a store that asks to sign in again is not a failure', async () => {
  const spec: StoreSpec<null> = {
    isLibraryPage: () => true,
    collect: () => Promise.resolve({ loginNeeded: true }),
  };
  assert.deepEqual(await probeAfter(null, spec), { state: 'login' });
});
