const test = require('node:test');
const assert = require('node:assert/strict');
const { openApp, kindlePayload, koboPayload } = require('./harness.cjs');

function fakeTauri(calls, replies = {}) {
  return () => ({
    core: {
      invoke: async (command, args) => {
        calls.push(JSON.parse(JSON.stringify({ command, args })));
        const reply = replies[command];
        return typeof reply === 'function' ? reply(args) : reply ?? null;
      },
    },
  });
}

async function pause(app) {
  await new Promise((r) => app.window.setTimeout(r, 20));
}

const kindleBook = kindlePayload([{ asin: 'B000000001', title: '架空の本', authors: ['山田 太郎'] }]);

test('the web version shows bookmarklets and no login windows', async () => {
  const app = await openApp();
  assert.equal(app.all('button.store-login').length, 0);
  assert.equal(app.all('a.bookmarklet').length, 2);
});

test('the desktop version offers a login window and a read button per store instead of bookmarklets', async () => {
  const app = await openApp({ tauri: fakeTauri([]) });
  assert.equal(app.all('a.bookmarklet').length, 0);
  assert.deepEqual(app.all('button.store-login').map((b) => b.textContent), ['Kindleにログイン', '楽天Koboにログイン']);
  assert.deepEqual(app.all('button.store-collect').map((b) => b.textContent), ['Kindleから読み込む', '楽天Koboから読み込む']);
});

test('the login button asks the app to open that store in its own window', async () => {
  const calls = [];
  const app = await openApp({ tauri: fakeTauri(calls) });
  await app.click('button.store-login[data-store="kobo"]');
  await pause(app);
  assert.deepEqual(calls, [{ command: 'open_store_window', args: { store: 'kobo' } }]);
  assert.equal(app.text('.notice'), '開いた窓で楽天Koboにログインし、本棚が出たら「楽天Koboから読み込む」を押してください');
});

test('the read button puts the list from that store window on the shelf', async () => {
  const calls = [];
  const app = await openApp({ tauri: fakeTauri(calls, { collect_from_store: kindleBook }) });
  await app.click('button.store-collect[data-store="kindle"]');
  await pause(app);
  assert.deepEqual(calls, [{ command: 'collect_from_store', args: { store: 'kindle' } }]);
  assert.deepEqual(app.titles(), ['架空の本']);
  assert.equal(app.text('.notice'), 'Kindleから1冊を取り込みました');
});

test('a list that belongs to the other store is refused', async () => {
  const app = await openApp({
    tauri: fakeTauri([], { collect_from_store: koboPayload([{ id: 'abc', title: '別の本', url: 'https://books.rakuten.co.jp/rk/abc/' }]) }),
  });
  await app.click('button.store-collect[data-store="kindle"]');
  await pause(app);
  assert.equal(app.all('.book').length, 0);
  assert.equal(app.text('.notice'), '送り元のページとデータのストアが一致しません');
});

test('a refusal from the app side is shown as it is', async () => {
  const app = await openApp({
    tauri: () => ({ core: { invoke: async () => Promise.reject('先に「Kindleにログイン」で窓を開いてください') } }),
  });
  await app.click('button.store-collect[data-store="kindle"]');
  await pause(app);
  assert.equal(app.text('.notice'), '先に「Kindleにログイン」で窓を開いてください');
});

test('the desktop version opens store pages through the app, not inside the window', async () => {
  const calls = [];
  const app = await openApp({ tauri: fakeTauri(calls, { collect_from_store: kindleBook }) });
  await app.click('button.store-collect[data-store="kindle"]');
  await pause(app);
  const link = app.doc.querySelector('.book .links a');
  const event = new app.window.MouseEvent('click', { bubbles: true, cancelable: true });
  link.dispatchEvent(event);
  await pause(app);
  assert.equal(event.defaultPrevented, true);
  assert.deepEqual(calls[1], { command: 'open_store_page', args: { url: 'https://www.amazon.co.jp/dp/B000000001' } });
});

test('the desktop version keeps the shelf on this computer by default', async () => {
  const first = await openApp({ tauri: fakeTauri([], { collect_from_store: kindleBook }) });
  assert.equal(first.doc.querySelector('input.persist').checked, true);
  await first.click('button.store-collect[data-store="kindle"]');
  await pause(first);
  const saved = { 'hondana.library.v1': first.window.localStorage.getItem('hondana.library.v1') };
  assert.match(saved['hondana.library.v1'], /B000000001/);
  const second = await openApp({ tauri: fakeTauri([]), storage: saved });
  assert.deepEqual(second.titles(), ['架空の本']);
});

test('turning saving off in the desktop version deletes the shelf and stays off', async () => {
  const first = await openApp({ tauri: fakeTauri([], { collect_from_store: kindleBook }) });
  await first.click('button.store-collect[data-store="kindle"]');
  await pause(first);
  const box = first.doc.querySelector('input.persist');
  box.checked = false;
  box.dispatchEvent(new first.window.Event('change', { bubbles: true }));
  await pause(first);
  assert.equal(first.window.localStorage.getItem('hondana.library.v1'), null);
  assert.equal(first.window.localStorage.getItem('hondana.persist'), '0');
  const second = await openApp({ tauri: fakeTauri([]), storage: { 'hondana.persist': '0' } });
  assert.equal(second.doc.querySelector('input.persist').checked, false);
  assert.equal(second.all('.book').length, 0);
});
