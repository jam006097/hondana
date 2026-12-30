const test = require('node:test');
const assert = require('node:assert/strict');
const { openApp, kindlePayload } = require('./harness.cjs');

function fakeTauri(calls, scan) {
  return () => ({
    core: {
      invoke: async (command, args) => {
        calls.push({ command, args });
        if (command === 'read_local_libraries') {
          return JSON.stringify(scan);
        }
        return null;
      },
    },
  });
}

const scan = [
  { store: 'kindle', payload: kindlePayload([{ asin: 'B000000001', title: '架空の本', authors: ['山田 太郎'] }]), error: null },
  { store: 'kobo', payload: null, error: 'このパソコンに楽天Koboアプリの本棚データが見つかりませんでした' },
];

test('the web version shows bookmarklets and no desktop button', async () => {
  const app = await openApp();
  assert.equal(app.all('button.local-import').length, 0);
  assert.equal(app.all('a.bookmarklet').length, 2);
});

test('the desktop version reads the local apps instead of using bookmarklets', async () => {
  const calls = [];
  const app = await openApp({ tauri: fakeTauri(calls, scan) });
  assert.equal(app.all('a.bookmarklet').length, 0);
  assert.equal(app.text('button.local-import'), 'このパソコンのアプリから読み込む');
  await app.click('button.local-import');
  await new Promise((r) => app.window.setTimeout(r, 20));
  assert.deepEqual(calls.map((c) => c.command), ['read_local_libraries']);
  assert.deepEqual(app.titles(), ['架空の本']);
  assert.equal(app.text('.notice'), 'Kindleから1冊を取り込みました。このパソコンに楽天Koboアプリの本棚データが見つかりませんでした');
});

test('the desktop version opens store pages through the app, not inside the window', async () => {
  const calls = [];
  const app = await openApp({ tauri: fakeTauri(calls, scan) });
  await app.click('button.local-import');
  await new Promise((r) => app.window.setTimeout(r, 20));
  const link = app.doc.querySelector('.book .links a');
  const event = new app.window.MouseEvent('click', { bubbles: true, cancelable: true });
  link.dispatchEvent(event);
  await new Promise((r) => app.window.setTimeout(r, 0));
  assert.equal(event.defaultPrevented, true);
  assert.deepEqual(JSON.parse(JSON.stringify(calls[1])), { command: 'open_store_page', args: { url: 'https://www.amazon.co.jp/dp/B000000001' } });
});

test('a broken reply from the desktop side is reported, not crashed', async () => {
  const calls = [];
  const app = await openApp({
    tauri: () => ({ core: { invoke: async (command) => (calls.push(command), 'not json') } }),
  });
  await app.click('button.local-import');
  await new Promise((r) => app.window.setTimeout(r, 20));
  assert.equal(app.text('.notice'), 'JSONとして読めませんでした');
  assert.equal(app.all('.book').length, 0);
});
