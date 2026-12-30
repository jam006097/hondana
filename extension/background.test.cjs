const test = require('node:test');
const assert = require('node:assert/strict');
const { hondanaHandleMessage } = require('./background.js');

const APP = 'https://hondana-efk.pages.dev';
const KOBO = 'https://books.rakuten.co.jp';
const KINDLE = 'https://read.amazon.co.jp';
const APP_TAB = 1;
const STORE_TAB = 2;
const HALF_HOUR_MS = 30 * 60 * 1000;

function fakeBrowser() {
  const calls = [];
  const saved = {};
  const clock = { now: 1000 };
  const browser = {
    now: () => clock.now,
    load: async (key) => saved[key],
    save: async (key, value) => {
      calls.push(['save', key]);
      saved[key] = value;
    },
    forget: async (key) => delete saved[key],
    openTab: async () => {
      calls.push(['open']);
      return STORE_TAB;
    },
    goTo: async (tab, url) => calls.push(['goTo', tab, url]),
    show: async (tab) => calls.push(['show', tab]),
    close: async (tab) => calls.push(['close', tab]),
    send: async (tab, message) => calls.push(['send', tab, message]),
  };
  return { browser, calls, saved, clock };
}

const from = (origin, tab) => ({ origin, tabId: tab });
const start = (browser, store = 'kobo') => hondanaHandleMessage(browser, { type: 'start', store }, from(APP, APP_TAB));

test('start remembers the request before the store page is opened', async () => {
  const { browser, calls } = fakeBrowser();
  await start(browser);
  assert.deepEqual(calls.map((call) => call[0]), ['open', 'save', 'goTo']);
  assert.deepEqual(calls[2], ['goTo', STORE_TAB, `${KOBO}/e-book/kobo/library/`]);
});

test('start opens the Kindle library for Kindle', async () => {
  const { browser, calls } = fakeBrowser();
  await start(browser, 'kindle');
  assert.deepEqual(calls[2], ['goTo', STORE_TAB, `${KINDLE}/kindle-library`]);
});

test('start is refused from other sites and for unknown stores', async () => {
  const { browser, calls } = fakeBrowser();
  await hondanaHandleMessage(browser, { type: 'start', store: 'kobo' }, from('https://evil.example', APP_TAB));
  await start(browser, 'toString');
  assert.deepEqual(calls, []);
});

test('a library page the user opened by themselves is left alone', async () => {
  const { browser } = fakeBrowser();
  assert.equal(await hondanaHandleMessage(browser, { type: 'ready' }, from(KOBO, STORE_TAB)), false);
});

test('only the tab opened from the app is told to collect', async () => {
  const { browser } = fakeBrowser();
  await start(browser);
  assert.equal(await hondanaHandleMessage(browser, { type: 'ready' }, from(KOBO, STORE_TAB)), true);
  assert.equal(await hondanaHandleMessage(browser, { type: 'ready' }, from(KOBO, 9)), false);
  assert.equal(await hondanaHandleMessage(browser, { type: 'ready' }, from(KINDLE, STORE_TAB)), false);
});

test('a request older than thirty minutes is ignored', async () => {
  const { browser, clock } = fakeBrowser();
  await start(browser);
  clock.now += HALF_HOUR_MS;
  assert.equal(await hondanaHandleMessage(browser, { type: 'ready' }, from(KOBO, STORE_TAB)), true);
  clock.now += 1;
  assert.equal(await hondanaHandleMessage(browser, { type: 'ready' }, from(KOBO, STORE_TAB)), false);
});

test('a collected list goes to the app tab once, then the store tab closes', async () => {
  const { browser, calls, saved } = fakeBrowser();
  await start(browser);
  calls.length = 0;
  const collected = { type: 'collected', text: '{}' };
  await hondanaHandleMessage(browser, collected, from(KOBO, STORE_TAB));
  await hondanaHandleMessage(browser, collected, from(KOBO, STORE_TAB));
  assert.deepEqual(calls, [
    ['send', APP_TAB, { type: 'deliver', origin: KOBO, text: '{}' }],
    ['show', APP_TAB],
    ['close', STORE_TAB],
  ]);
  assert.deepEqual(saved, {});
});

test('a list from another origin or tab never reaches the app', async () => {
  const { browser, calls } = fakeBrowser();
  await start(browser);
  calls.length = 0;
  await hondanaHandleMessage(browser, { type: 'collected', text: '{}' }, from(KINDLE, STORE_TAB));
  await hondanaHandleMessage(browser, { type: 'collected', text: '{}' }, from(KOBO, 9));
  assert.deepEqual(calls, []);
});

test('a failure is reported to the app and the store tab stays for another try', async () => {
  const { browser, calls } = fakeBrowser();
  await start(browser);
  calls.length = 0;
  await hondanaHandleMessage(browser, { type: 'failed', reason: 'HTTP 500' }, from(KOBO, STORE_TAB));
  assert.deepEqual(calls, [['send', APP_TAB, { type: 'failed', reason: 'HTTP 500' }]]);
  assert.equal(await hondanaHandleMessage(browser, { type: 'ready' }, from(KOBO, STORE_TAB)), true);
});
