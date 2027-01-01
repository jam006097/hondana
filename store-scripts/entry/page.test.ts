import assert from 'node:assert/strict';
import test, { afterEach } from 'node:test';
import { JSDOM } from 'jsdom';
import { hontoReaderPage } from '../stores/honto/reader.ts';
import { koboReaderPage } from '../stores/kobo/reader.ts';
import { goTo } from '../shared/open-book.ts';
import {
  asList,
  asRecord,
  browserPage,
  errorText,
  LoginNeeded,
} from '../shared/page.ts';

type Asked = [path: string, init?: RequestInit];

const SHELF = 'https://honto.jp/my/shelf.html';

const SENT_AWAY = 'opaqueredirect';

interface Reply {
  ok: boolean;
  status: number;
  body: string;
  type?: string;
}

function inBrowser(reply: Reply) {
  const { window } = new JSDOM('<p>本棚</p>', { url: SHELF });
  const asked: Asked[] = [];
  const fetch = (...request: Asked) => {
    asked.push(request);
    return Promise.resolve({
      ...reply,
      url: 'https://honto.jp/reg/login.html?from=shelf',
      text: () => Promise.resolve(reply.body),
      json: () => Promise.resolve(JSON.parse(reply.body) as unknown),
    });
  };
  Object.assign(window, { fetch });
  Object.assign(globalThis, { window });
  return asked;
}

const before = Object.getOwnPropertyDescriptor(globalThis, 'window');

afterEach(() => {
  Reflect.deleteProperty(globalThis, 'window');
  if (before) {
    Object.defineProperty(globalThis, 'window', before);
  }
});

test('the page knows where it is and what it shows', () => {
  inBrowser({ ok: true, status: 200, body: '' });
  const page = browserPage();
  assert.equal(page.hostname + page.pathname, 'honto.jp/my/shelf.html');
  assert.equal(page.document.body.textContent, '本棚');
});

test('a fetched page tells where the store really led', async () => {
  inBrowser({ ok: true, status: 200, body: '<p>会員ID</p>' });
  const fetched = await browserPage().fetchPage('/my/shelf.html');
  assert.equal(fetched.path, '/reg/login.html');
  assert.equal(fetched.document.body.textContent, '会員ID');
});

test('a refused request is an error, not an empty answer', async () => {
  inBrowser({ ok: false, status: 403, body: '{}' });
  await assert.rejects(browserPage().fetchJson('/x'), /HTTP 403/);
});

test('being sent elsewhere for a list means signing in', async () => {
  const asked = inBrowser({ ok: false, status: 0, body: '', type: SENT_AWAY });
  await assert.rejects(browserPage().fetchJson('/list'), LoginNeeded);
  assert.equal(asked[0]?.[1]?.redirect, 'manual');
});

test('a store that cannot be reached is told in plain words', async () => {
  inBrowser({ ok: true, status: 200, body: '' });
  const fetch = () => Promise.reject(new TypeError('Load failed'));
  Object.assign(window, { fetch });
  const page = browserPage();
  await assert.rejects(page.fetchJson('/list'), /つながりませんでした/);
  await assert.rejects(page.fetchPage('/list'), /つながりませんでした/);
});

test('a reply cut off halfway is told in plain words', async () => {
  inBrowser({ ok: true, status: 200, body: '' });
  const text = () => Promise.reject(new TypeError('Load failed'));
  const fetch = () => Promise.resolve({ ok: true, status: 200, text });
  Object.assign(window, { fetch });
  await assert.rejects(browserPage().fetchJson('/x'), /つながりませんでした/);
});

test('an answer that is no json is an unknown reply', async () => {
  inBrowser({ ok: true, status: 200, body: '<html>' });
  assert.equal(await browserPage().fetchJson('/x'), null);
});

test('json answers are handed over as they are', async () => {
  const asked = inBrowser({ ok: true, status: 200, body: '{"a":1}' });
  assert.deepEqual(await browserPage().fetchJson('/list'), { a: 1 });
  assert.equal(asked[0]?.[0], '/list');
});

test('the Kobo reader link is asked for with json', async () => {
  const asked = inBrowser({ ok: true, status: 200, body: '{"b":2}' });
  const reply = await koboReaderPage().postJson('/link', { productId: 'x' });
  assert.deepEqual(reply, { b: 2 });
  assert.equal(asked[0]?.[1]?.method, 'POST');
  assert.equal(asked[0][1].body, '{"productId":"x"}');
  assert.equal(asked[0][1].redirect, 'manual');
  const type = new Headers(asked[0][1].headers).get('content-type');
  assert.match(type ?? '', /^application\/json/);
});

test('the honto reader link is asked for as a form', async () => {
  const asked = inBrowser({ ok: true, status: 200, body: 'ok' });
  const page = hontoReaderPage();
  assert.equal(await page.postForm('/view', { a: '1', b: 'あ' }), 'ok');
  assert.equal(asked[0]?.[1]?.body, 'a=1&b=%E3%81%82');
  const type = new Headers(asked[0][1].headers).get('content-type');
  assert.match(type ?? '', /^application\/x-www-form-urlencoded/);
});

test('opening a book moves the page itself', () => {
  const went: string[] = [];
  const location = { assign: (link: string) => went.push(link) };
  Object.assign(globalThis, { window: { location } });
  goTo('https://readnow.kobo.com/');
  assert.deepEqual(went, ['https://readnow.kobo.com/']);
});

test('answers of an unexpected shape become nothing', () => {
  assert.equal(asRecord(null), null);
  assert.equal(asRecord('text'), null);
  assert.deepEqual(asList({ length: 1 }), []);
  assert.deepEqual(asList([null, { a: 1 }, 2]), [{}, { a: 1 }, {}]);
});

test('an error is told in its own words', () => {
  assert.equal(errorText(new Error('HTTP 500')), 'HTTP 500');
  assert.equal(errorText('止まった'), '止まった');
});

test('no request takes a reply the browser kept', async () => {
  const asked = inBrowser({ ok: true, status: 200, body: '{"a":1}' });
  const page = browserPage();
  await page.fetchJson('/list');
  await page.fetchPage('/my/shelf.html');
  const caches = asked.map(([, init]) => init?.cache);
  assert.deepEqual(caches, ['no-store', 'no-store']);
});
