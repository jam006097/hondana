const test = require('node:test');
const assert = require('node:assert/strict');
const { JSDOM } = require('jsdom');
const { hondanaConnectApp } = require('./app-page.js');

const KOBO = 'https://books.rakuten.co.jp';

function openPage() {
  const dom = new JSDOM(
    `<main><section class="panel"><h2>取り込む</h2>
    <a class="bookmarklet" href="javascript:hondanaRunKindle()">Kindle</a>
    <a class="bookmarklet" href="javascript:hondanaRunKobo()">Kobo</a><a id="other" href="#x">他</a></section></main>`,
    { url: 'https://hondana-efk.pages.dev/' },
  );
  const { window } = dom;
  const sent = [];
  const received = [];
  window.addEventListener('message', (event) => received.push({ origin: event.origin, data: event.data }));
  const receive = hondanaConnectApp({ window, send: (message) => sent.push(message), isUserClick: () => true });
  const click = (selector) => {
    const event = new window.MouseEvent('click', { bubbles: true, cancelable: true });
    window.document.querySelector(selector).dispatchEvent(event);
    return event;
  };
  const status = () => (window.document.querySelector('.hondana-extension-status') || { textContent: '' }).textContent;
  return { window, sent, received, receive, click, status };
}

test('marks the page so the bookmark instructions can be hidden', () => {
  const { window } = openPage();
  assert.ok(window.document.documentElement.hasAttribute('data-hondana-extension'));
});

test('each import button starts its own store instead of running the link', () => {
  const page = openPage();
  assert.ok(page.click('a[href*=Kindle]').defaultPrevented);
  assert.ok(page.click('a[href*=Kobo]').defaultPrevented);
  assert.deepEqual(page.sent, [{ type: 'start', store: 'kindle' }, { type: 'start', store: 'kobo' }]);
  assert.match(page.status(), /ログイン/);
});

test('other links keep working', () => {
  const page = openPage();
  assert.equal(page.click('#other').defaultPrevented, false);
  assert.deepEqual(page.sent, []);
});

test('clicks made by scripts are ignored', () => {
  const { window } = new JSDOM('<a class="bookmarklet" href="javascript:hondanaRunKobo()">Kobo</a>');
  const sent = [];
  hondanaConnectApp({ window, send: (message) => sent.push(message), isUserClick: (event) => event.isTrusted });
  window.document.querySelector('a').dispatchEvent(new window.MouseEvent('click', { bubbles: true, cancelable: true }));
  assert.deepEqual(sent, []);
});

test('hands the list to the app with the origin it was read from', () => {
  const page = openPage();
  page.click('a[href*=Kobo]');
  page.receive({ type: 'deliver', origin: KOBO, text: '{"a":1}' });
  assert.deepEqual(page.received, [{ origin: KOBO, data: '{"a":1}' }]);
  assert.equal(page.status(), '');
});

test('shows a failure as text', () => {
  const page = openPage();
  page.receive({ type: 'failed', reason: '<b>HTTP 500</b>' });
  assert.equal(page.status(), '取り込めませんでした: <b>HTTP 500</b>');
});
