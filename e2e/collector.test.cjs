const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { JSDOM } = require('jsdom');

const dir = process.env.HONDANA_COLLECTORS;
const read = (name) => fs.readFileSync(path.join(dir, name), 'utf8');

function storePage(url, replies) {
  const dom = new JSDOM('<!DOCTYPE html><html><body></body></html>', { url, runScripts: 'outside-only' });
  const { window } = dom;
  const fetched = [];
  window.fetch = async (request) => {
    fetched.push(request);
    const body = replies(request);
    return { ok: true, status: 200, url: new URL(request, url).href, json: async () => body, text: async () => body };
  };
  return { window, fetched };
}

async function probeUntilSettled(window) {
  for (let i = 0; i < 50; i += 1) {
    const raw = window.eval(read('probe.js'));
    if (raw !== null && JSON.parse(raw).state !== 'running') {
      return JSON.parse(raw);
    }
    await new Promise((resolve) => window.setTimeout(resolve, 0));
  }
  return null;
}

test('before the app starts collecting, the probe finds nothing', () => {
  const { window } = storePage('https://read.amazon.co.jp/kindle-library', () => ({}));
  assert.equal(window.eval(read('probe.js')), null);
});

test('the kindle collector the app injects reads the library and leaves it for the probe', async () => {
  const { window, fetched } = storePage('https://read.amazon.co.jp/kindle-library', () => ({
    itemsList: [{ asin: 'B000000001', title: '架空の本', authors: '山田 太郎' }],
  }));
  const before = new Set(Object.keys(window));
  window.eval(read('kindle.js'));
  const result = await probeUntilSettled(window);
  assert.equal(result.state, 'done');
  assert.deepEqual(JSON.parse(result.payload).items.map((i) => i.title), ['架空の本']);
  assert.equal(fetched.length, 1);
  assert.ok(fetched[0].startsWith('/kindle-library/search?'));
  const added = Object.keys(window).filter((key) => !before.has(key)).sort();
  assert.deepEqual(added, ['__hondanaDesktopProbe', '__hondanaDesktopResult']);
});

test('the kobo collector the app injects pages through the library', async () => {
  const { window, fetched } = storePage('https://books.rakuten.co.jp/e-book/kobo/library/', (request) =>
    request.includes('pn=1')
      ? { result: { items: [{ productId: 'abc123', title: '一冊目', contributors: 'A' }], meta: { endNum: 1, sumCount: 2 } } }
      : { result: { items: [{ productId: 'def456', title: '二冊目', contributors: 'B' }], meta: { endNum: 2, sumCount: 2 } } },
  );
  window.eval(read('kobo.js'));
  const result = await probeUntilSettled(window);
  assert.deepEqual(JSON.parse(result.payload).items.map((i) => i.title), ['一冊目', '二冊目']);
  assert.equal(fetched.length, 2);
});

test('the honto collector the app injects reads the shelf from any honto page', async () => {
  const row = (page) => `<p>2 件中 ${page} 件～ ${page} 件を表示</p><a id="dy_030_prdNm[0]" href="https://honto.jp/ebook/pd_${page}.html">架空の本 ${page}</a>`;
  const { window, fetched } = storePage('https://honto.jp/my.html', (request) => row(request.endsWith('pgno=2') ? 2 : 1));
  window.eval(read('honto.js'));
  const result = await probeUntilSettled(window);
  assert.deepEqual(JSON.parse(result.payload).items.map((i) => i.id), ['1', '2']);
  assert.ok(fetched.every((path) => path.startsWith('/my/shelf.html?')));
});

test('on the sign-in page the collector says to open the library first and sends nothing', async () => {
  const { window, fetched } = storePage('https://www.amazon.co.jp/ap/signin', () => ({}));
  window.eval(read('kindle.js'));
  const result = await probeUntilSettled(window);
  assert.equal(result.state, 'failed');
  assert.equal(fetched.length, 0);
});
