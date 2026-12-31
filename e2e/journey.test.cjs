const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { JSDOM } = require('jsdom');
const { openApp } = require('./harness.cjs');

const dir = process.env.HONDANA_COLLECTORS;
const read = (name) => fs.readFileSync(path.join(dir, name), 'utf8');
const SAMPLE_ID = '12345678';

const hontoShelf = `<script>Honto.Common.Ajax.blockData["a1"] = {"blockId":11111111,"className":"MemDisplayMyBookShelfListPc"};</script>
  <p>1 件中 1 件～ 1 件を表示</p><a id="dy_030_prdNm[0]" href="https://honto.jp/ebook/pd_${SAMPLE_ID}.html">架空の本</a>`;

const JOURNEYS = {
  kindle: {
    shelf: 'https://read.amazon.co.jp/kindle-library',
    reader: /^https:\/\/read\.amazon\.co\.jp\/.*B000000001$/,
    page: '',
    answer: () => ({ itemsList: [{ asin: 'B000000001', title: '架空の本', webReaderUrl: 'https://read.amazon.co.jp/?asin=B000000001' }] }),
  },
  kobo: {
    shelf: 'https://books.rakuten.co.jp/e-book/kobo/library/',
    reader: /^https:\/\/readnow\.kobo\.com\//,
    page: '',
    answer: (request) =>
      request.endsWith('webreaderAuthLink')
        ? { result: { resultCode: '00', url: 'https://readnow.kobo.com/book' } }
        : { result: { items: [{ productId: SAMPLE_ID, title: '架空の本' }], meta: { endNum: 1, sumCount: 1 } } },
  },
  honto: {
    shelf: 'https://honto.jp/my/shelf.html',
    reader: /^https:\/\/bs\.web-viewer\.honto\.jp\//,
    page: hontoShelf,
    answer: (request) => (request === '/view_interface.php' ? '{"url":"https://bs.web-viewer.honto.jp/viewer/"}' : hontoShelf),
  },
};

async function runInStorePage(journey, program) {
  const { window } = new JSDOM(`<!DOCTYPE html>${journey.page}`, { url: journey.shelf, runScripts: 'outside-only' });
  const went = [];
  window.arrive = (url) => went.push(url);
  window.fetch = async (request) => {
    const body = journey.answer(request);
    return { ok: true, status: 200, url: new URL(request, journey.shelf).href, json: async () => body, text: async () => body };
  };
  window.eval(program.replaceAll('window.location.assign(', 'window.arrive('));
  for (let i = 0; i < 50; i += 1) {
    const raw = window.eval(read('probe.js'));
    const probe = raw === null ? { state: 'running' } : JSON.parse(raw);
    if (went.length > 0 || probe.state !== 'running') {
      return { went: went[0], probe };
    }
    await new Promise((resolve) => window.setTimeout(resolve, 0));
  }
  throw new Error('ストアのページが終わらない');
}

function appOnStorePages(journeys, arrived) {
  return () => ({
    core: {
      invoke: async (command, args) => {
        if (command === 'collect_from_store') {
          return (await runInStorePage(journeys[args.store], read(`${args.store}.js`))).probe.payload;
        }
        if (command === 'open_kindle_book') {
          arrived.push(args.url);
        }
        if (command === 'open_in_reader') {
          assert.equal(args.id, SAMPLE_ID);
          const { went, probe } = await runInStorePage(journeys[args.store], read(`${args.store}-reader.js`));
          if (!went) {
            return Promise.reject(probe.message || probe.state);
          }
          arrived.push(went);
        }
        if (command === 'open_store_page') {
          arrived.push(`outside the app: ${args.url}`);
        }
        return null;
      },
    },
  });
}

test('every store the app offers has a journey from its shelf to its reader', async () => {
  const app = await openApp({ tauri: appOnStorePages(JOURNEYS, []) });
  assert.deepEqual(app.all('button.store-collect').map((b) => b.dataset.store).sort(), Object.keys(JOURNEYS).sort());
});

for (const [store, journey] of Object.entries(JOURNEYS)) {
  test(`${store}: reading the shelf and pressing the book arrives at the store reader`, async () => {
    const arrived = [];
    const app = await openApp({ tauri: appOnStorePages(JOURNEYS, arrived) });
    await app.click(`button.store-collect[data-store="${store}"]`);
    for (let i = 0; i < 10; i += 1) await app.pause();
    assert.deepEqual(app.titles(), ['架空の本']);
    await app.click('.shelf .book a.open-cover');
    for (let i = 0; i < 10; i += 1) await app.pause();
    assert.equal(arrived.length, 1, app.text('.opening-text'));
    assert.match(arrived[0], journey.reader);
    assert.equal(app.all('.opening').length, 0);
  });
}
