import assert from 'node:assert/strict';
import test from 'node:test';
import { JSDOM } from 'jsdom';
import { hontoReaderPage } from './honto-reader.ts';
import { koboReaderPage } from './kobo-reader.ts';
import { goTo } from './open-book.ts';
import { asList, asRecord, browserPage, errorText } from './page.ts';

type Asked = [path: string, init?: RequestInit];

const SHELF = 'https://honto.jp/my/shelf.html';

function inBrowser(reply: { ok: boolean; status: number; body: string }) {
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
});

test('the honto reader link is asked for as a form', async () => {
  const asked = inBrowser({ ok: true, status: 200, body: 'ok' });
  const page = hontoReaderPage();
  assert.equal(await page.postForm('/view', { a: '1', b: 'あ' }), 'ok');
  assert.equal(asked[0]?.[1]?.body, 'a=1&b=%E3%81%82');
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
