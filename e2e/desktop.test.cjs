const test = require('node:test');
const assert = require('node:assert/strict');
const { openApp, kindlePayload, koboPayload } = require('./harness.cjs');

function fakeTauri(calls, replies = {}) {
  return () => ({
    core: {
      invoke: async (command, args) => {
        if (command !== 'check_for_update') {
          calls.push(JSON.parse(JSON.stringify({ command, args })));
        }
        const reply = replies[command];
        return typeof reply === 'function' ? reply(args) : reply ?? null;
      },
    },
  });
}

const kindleBook = kindlePayload([{ asin: 'B000000001', title: '架空の本', authors: ['山田 太郎'] }]);

test('offers a login window and a read button per store, and no bookmarklets', async () => {
  const app = await openApp({ tauri: fakeTauri([]) });
  assert.equal(app.all('a.bookmarklet').length, 0);
  assert.deepEqual(app.all('button.store-login').map((b) => b.textContent), ['Kindleにログイン', '楽天Koboにログイン', 'hontoにログイン']);
  assert.deepEqual(app.all('button.store-collect').map((b) => b.textContent), ['Kindleから読み込む', '楽天Koboから読み込む', 'hontoから読み込む']);
});

test('the login button asks the app to open that store in its own window', async () => {
  const calls = [];
  const app = await openApp({ tauri: fakeTauri(calls) });
  await app.click('button.store-login[data-store="kobo"]');
  await app.pause();
  assert.deepEqual(calls, [{ command: 'open_store_window', args: { store: 'kobo' } }]);
  assert.equal(app.text('.notice'), '開いた窓で楽天Koboにログインし、本棚が出たら「楽天Koboから読み込む」を押してください');
});

test('the read button puts the list from that store window on the shelf', async () => {
  const calls = [];
  const app = await openApp({ tauri: fakeTauri(calls, { collect_from_store: kindleBook }) });
  await app.click('button.store-collect[data-store="kindle"]');
  await app.pause();
  assert.deepEqual(calls, [{ command: 'collect_from_store', args: { store: 'kindle' } }]);
  assert.deepEqual(app.titles(), ['架空の本']);
  assert.equal(app.text('.notice'), 'Kindleから1冊を取り込みました');
});

test('a list that belongs to the other store is refused', async () => {
  const app = await openApp({
    tauri: fakeTauri([], { collect_from_store: koboPayload([{ id: 'abc', title: '別の本', url: 'https://books.rakuten.co.jp/rk/abc/' }]) }),
  });
  await app.click('button.store-collect[data-store="kindle"]');
  await app.pause();
  assert.equal(app.all('.book').length, 0);
  assert.equal(app.text('.notice'), '送り元のページとデータのストアが一致しません');
});

test('a refusal from the app side is shown as it is', async () => {
  const app = await openApp({
    tauri: () => ({ core: { invoke: async () => Promise.reject('先に「Kindleにログイン」で窓を開いてください') } }),
  });
  await app.click('button.store-collect[data-store="kindle"]');
  await app.pause();
  assert.equal(app.text('.notice'), '先に「Kindleにログイン」で窓を開いてください');
});

test('a Kindle book opens in the app reader window, not inside the shelf', async () => {
  const calls = [];
  const app = await openApp({ tauri: fakeTauri(calls, { collect_from_store: kindleBook }) });
  await app.click('button.store-collect[data-store="kindle"]');
  await app.pause();
  const link = app.doc.querySelector('.book .links a');
  const event = new app.window.MouseEvent('click', { bubbles: true, cancelable: true });
  link.dispatchEvent(event);
  await app.pause();
  assert.equal(event.defaultPrevented, true);
  assert.deepEqual(calls[1], { command: 'open_kindle_book', args: { url: 'https://read.amazon.co.jp/?asin=B000000001' } });
});

test('the desktop version keeps the shelf on this computer by default', async () => {
  const first = await openApp({ tauri: fakeTauri([], { collect_from_store: kindleBook }) });
  assert.equal(first.doc.querySelector('input.persist').checked, true);
  await first.click('button.store-collect[data-store="kindle"]');
  await first.pause();
  const saved = { 'hondana.library.v1': first.window.localStorage.getItem('hondana.library.v1') };
  assert.match(saved['hondana.library.v1'], /B000000001/);
  const second = await openApp({ tauri: fakeTauri([]), storage: saved });
  assert.deepEqual(second.titles(), ['架空の本']);
});

test('turning saving off in the desktop version deletes the shelf and stays off', async () => {
  const first = await openApp({ tauri: fakeTauri([], { collect_from_store: kindleBook }) });
  await first.click('button.store-collect[data-store="kindle"]');
  await first.pause();
  await first.check('input.persist', false);
  assert.equal(first.window.localStorage.getItem('hondana.library.v1'), null);
  assert.equal(first.window.localStorage.getItem('hondana.persist'), '0');
  const second = await openApp({ tauri: fakeTauri([]), storage: { 'hondana.persist': '0' } });
  assert.equal(second.doc.querySelector('input.persist').checked, false);
  assert.equal(second.all('.book').length, 0);
});

test('a refusal to open the login window is shown as it is', async () => {
  const app = await openApp({
    tauri: () => ({ core: { invoke: async () => Promise.reject('窓を開けませんでした: テスト') } }),
  });
  await app.click('button.store-login[data-store="kindle"]');
  await app.pause();
  assert.equal(app.text('.notice'), '窓を開けませんでした: テスト');
});

test('while a store is being read the screen says so', async () => {
  let release;
  const app = await openApp({
    tauri: fakeTauri([], { collect_from_store: () => new Promise((resolve) => (release = resolve)) }),
  });
  await app.click('button.store-collect[data-store="kobo"]');
  assert.equal(app.text('.notice'), '楽天Koboの本棚を読み込んでいます…');
  release(koboPayload([]));
  await app.pause();
  assert.equal(app.text('.notice'), '楽天Koboから0冊を取り込みました');
});

test('reading again replaces that store and keeps the other', async () => {
  const replies = { collect_from_store: (args) => (args.store === 'kindle' ? kindleBook : koboPayload([{ id: 'abc', title: 'Koboの本', url: 'https://books.rakuten.co.jp/rk/abc/' }])) };
  const app = await openApp({ tauri: fakeTauri([], replies) });
  await app.click('button.store-collect[data-store="kindle"]');
  await app.pause();
  await app.click('button.store-collect[data-store="kobo"]');
  await app.pause();
  await app.click('button.store-collect[data-store="kindle"]');
  await app.pause();
  assert.deepEqual(app.titles(), ['Koboの本', '架空の本']);
  assert.equal(app.text('.counts'), 'Kindle 1冊・楽天Kobo 1冊・表示 2冊');
});

test('the desktop version says the saved shelf lives on this computer', async () => {
  const app = await openApp({ tauri: fakeTauri([]) });
  assert.equal(app.text('label:has(input.persist)'), 'このパソコンに保存する（オフならアプリを閉じると消えます）');
});

test('the desktop version explains that login stays on this computer and is never read', async () => {
  const app = await openApp({ tauri: fakeTauri([]) });
  const panel = app.doc.body.textContent;
  assert.match(panel, /ログイン状態は普通のブラウザと同じくこのパソコンの中だけに残ります/);
  assert.match(panel, /入力した内容をこのアプリが見たり保存したりすることはありません/);
});

test('while a store is being read, the read buttons cannot be pressed again', async () => {
  let release;
  const calls = [];
  const app = await openApp({
    tauri: fakeTauri(calls, { collect_from_store: () => new Promise((resolve) => (release = resolve)) }),
  });
  await app.click('button.store-collect[data-store="kindle"]');
  assert.deepEqual(app.all('button.store-collect').map((b) => b.disabled), [true, true, true]);
  await app.click('button.store-collect[data-store="kobo"]');
  assert.equal(calls.filter((c) => c.command === 'collect_from_store').length, 1);
  release(kindleBook);
  await app.pause();
  assert.deepEqual(app.all('button.store-collect').map((b) => b.disabled), [false, false, false]);
});

test('a failed read is shown as an error and frees the buttons', async () => {
  const app = await openApp({
    tauri: () => ({ core: { invoke: async () => Promise.reject('開いた窓でKindleにログインしてから、もう一度「Kindleから読み込む」を押してください') } }),
  });
  await app.click('button.store-collect[data-store="kindle"]');
  await app.pause();
  assert.ok(app.doc.querySelector('.notice').classList.contains('notice-error'));
  assert.equal(app.doc.querySelector('button.store-collect').disabled, false);
});

test('the desktop version points to the read buttons when the shelf is empty', async () => {
  const app = await openApp({ tauri: fakeTauri([]) });
  assert.equal(app.text('.empty'), 'まだ本がありません。上の「…から読み込む」を押すと、ここに並びます。');
  assert.match(app.text('.site-footer'), /本の一覧はこのパソコンの外へ送りません/);
});

test('reading is the main action and the login window is the secondary one', async () => {
  const app = await openApp({ tauri: fakeTauri([]) });
  assert.ok(app.all('button.store-collect').every((b) => b.classList.contains('primary')));
  assert.ok(app.all('button.store-login').every((b) => b.classList.contains('secondary')));
});

test('the desktop version checks for a new version once when it starts', async () => {
  const commands = [];
  const app = await openApp({ tauri: () => ({ core: { invoke: async (command) => (commands.push(command), null) } }) });
  await app.pause();
  assert.deepEqual(commands, ['check_for_update']);
  assert.equal(app.all('.update').length, 0);
});

test('a new version is offered with one button', async () => {
  const app = await openApp({ tauri: fakeTauri([], { check_for_update: '0.2.0' }) });
  await app.pause();
  assert.equal(app.text('.update p'), '新しい版（0.2.0）があります');
  assert.equal(app.text('button.install-update'), '更新して再起動');
});

test('a failed update check stays quiet', async () => {
  const app = await openApp({ tauri: fakeTauri([], { check_for_update: () => Promise.reject('新しい版を確かめられませんでした') }) });
  await app.pause();
  assert.equal(app.all('.update').length, 0);
  assert.equal(app.text('.notice'), '');
});

test('pressing the update button installs and says the app will restart', async () => {
  const calls = [];
  const app = await openApp({ tauri: fakeTauri(calls, { check_for_update: '0.2.0', install_update: () => new Promise(() => {}) }) });
  await app.pause();
  await app.click('button.install-update');
  assert.deepEqual(calls, [{ command: 'install_update' }]);
  assert.equal(app.text('.notice'), '更新しています。終わるとアプリが再起動します…');
  assert.equal(app.doc.querySelector('button.install-update').disabled, true);
});

test('a failed update is shown as an error and can be tried again', async () => {
  const app = await openApp({
    tauri: fakeTauri([], { check_for_update: '0.2.0', install_update: () => Promise.reject('更新できませんでした。時間をおいてもう一度試してください') }),
  });
  await app.pause();
  await app.click('button.install-update');
  await app.pause();
  assert.equal(app.text('.notice'), '更新できませんでした。時間をおいてもう一度試してください');
  assert.ok(app.doc.querySelector('.notice').classList.contains('notice-error'));
  assert.equal(app.doc.querySelector('button.install-update').disabled, false);
});

const koboBook = koboPayload([{ id: 'abc123', title: '架空の漫画' }]);

async function shelfWithKobo(calls, open) {
  const app = await openApp({ tauri: fakeTauri(calls, { collect_from_store: koboBook, open_in_reader: open }) });
  await app.click('button.store-collect[data-store="kobo"]');
  await app.pause();
  calls.length = 0;
  return app;
}

test('a Kobo book opens straight in its reader through the app', async () => {
  const calls = [];
  let release;
  const app = await shelfWithKobo(calls, () => new Promise((resolve) => (release = resolve)));
  await app.click('.book a.open-cover');
  await app.click('.book .links a');
  assert.deepEqual(calls, [{ command: 'open_in_reader', args: { store: 'kobo', id: 'abc123' } }]);
  assert.equal(app.text('.opening-text'), '楽天Koboで本を開いています。準備に数秒かかることがあります…');
  assert.equal(app.all('.opening .spinner').length, 1);
  release(null);
  await app.pause();
  assert.equal(app.all('.opening').length, 0);
});

test('a Kobo book that cannot be read in a browser says so next to the shelf', async () => {
  const app = await shelfWithKobo([], () => Promise.reject('この本はブラウザでは読めません'));
  await app.click('.book .links a');
  await app.pause();
  assert.match(app.text('.opening'), /この本はブラウザでは読めません/);
  assert.ok(app.doc.querySelector('.opening').classList.contains('notice-error'));
  await app.click('.opening button');
  assert.equal(app.all('.opening').length, 0);
});

test('if the app reader window cannot open, a Kindle book falls back to the browser', async () => {
  const calls = [];
  const app = await openApp({
    tauri: fakeTauri(calls, { collect_from_store: kindleBook, open_kindle_book: () => Promise.reject('だめ') }),
  });
  await app.click('button.store-collect[data-store="kindle"]');
  await app.pause();
  calls.length = 0;
  await app.click('.book .links a');
  await app.pause();
  assert.deepEqual(calls.map((c) => c.command), ['open_kindle_book', 'open_store_page']);
  assert.equal(app.all('.opening').length, 0);
});

async function desktopWithKindleShelf(replies) {
  const calls = [];
  const saved = await openApp({ tauri: fakeTauri([], { collect_from_store: kindleBook }) });
  await saved.click('button.store-collect[data-store="kindle"]');
  await saved.pause();
  const storage = { 'hondana.library.v1': saved.window.localStorage.getItem('hondana.library.v1') };
  const app = await openApp({ storage, tauri: fakeTauri(calls, replies) });
  return { app, calls, timers: () => app.timers };
}

test('the app never reads the stores on its own', async () => {
  const { app, calls, timers } = await desktopWithKindleShelf({ collect_from_store: kindleBook });
  assert.equal(timers().filter((t) => t.every).length, 0);
  timers().forEach((t) => t.fn());
  await app.pause();
  assert.deepEqual(calls.filter((c) => c.command === 'collect_from_store'), []);
});

test('the refresh button reads every store on the shelf and says what changed', async () => {
  const kindleNow = kindlePayload([
    { asin: 'B000000001', title: '架空の本', authors: ['山田 太郎'] },
    { asin: 'B000000009', title: '架空の新刊', authors: ['山田 太郎'] },
  ]);
  const calls = [];
  const replies = { collect_from_store: ({ store }) => (store === 'kindle' ? kindleNow : koboBook) };
  const saved = await openApp({ tauri: fakeTauri([], { collect_from_store: ({ store }) => (store === 'kindle' ? kindleBook : koboBook) }) });
  await saved.click('button.store-collect[data-store="kindle"]');
  await saved.pause();
  await saved.click('button.store-collect[data-store="kobo"]');
  await saved.pause();
  const app = await openApp({ storage: { 'hondana.library.v1': saved.window.localStorage.getItem('hondana.library.v1') }, tauri: fakeTauri(calls, replies) });
  assert.equal(app.text('button.refresh-list'), '一覧を更新');
  await app.click('button.refresh-list');
  await app.pause();
  await app.pause();
  assert.deepEqual(calls.filter((c) => c.command === 'collect_from_store').map((c) => c.args.store), ['kindle', 'kobo']);
  assert.deepEqual(app.titles().sort(), ['架空の新刊', '架空の本', '架空の漫画'].sort());
  assert.equal(app.text('.notice'), '一覧を更新しました（Kindle 新しく1冊）');
});

async function kindleAndKoboShelf(replies) {
  const calls = [];
  const saved = await openApp({ tauri: fakeTauri([], { collect_from_store: ({ store }) => (store === 'kindle' ? kindleBook : koboBook) }) });
  await saved.click('button.store-collect[data-store="kindle"]');
  await saved.pause();
  await saved.click('button.store-collect[data-store="kobo"]');
  await saved.pause();
  const app = await openApp({ storage: { 'hondana.library.v1': saved.window.localStorage.getItem('hondana.library.v1') }, tauri: fakeTauri(calls, replies) });
  return { app, calls };
}

test('a store that fails after another was updated says which were updated and where it stopped', async () => {
  const kindleNow = kindlePayload([
    { asin: 'B000000001', title: '架空の本', authors: ['山田 太郎'] },
    { asin: 'B000000009', title: '架空の新刊', authors: ['山田 太郎'] },
  ]);
  const { app } = await kindleAndKoboShelf({ collect_from_store: ({ store }) => (store === 'kindle' ? kindleNow : Promise.reject('ログインしてください')) });
  await app.click('button.refresh-list');
  await app.pause();
  await app.pause();
  assert.equal(app.text('.notice'), 'Kindle（新しく1冊）は更新しました。楽天Koboで止まりました。ログインしてください');
  assert.ok(app.titles().includes('架空の新刊'));
});

test('a store whose list has no readable books keeps its books and the refresh goes on', async () => {
  const calls = [];
  const koboNow = koboPayload([{ id: 'abc123', title: '架空の漫画' }, { id: 'new999', title: '架空の続き' }]);
  const { app } = await kindleAndKoboShelf({ collect_from_store: ({ store }) => { calls.push(store); return store === 'kindle' ? kindlePayload([]) : koboNow; } });
  await app.click('button.refresh-list');
  await app.pause();
  await app.pause();
  assert.deepEqual(calls, ['kindle', 'kobo']);
  assert.deepEqual([...app.titles()].sort(), ['架空の本', '架空の漫画', '架空の続き'].sort());
  assert.equal(app.text('.notice'), '一覧を更新しました（楽天Kobo 新しく1冊）。Kindleは一覧から本を読み取れなかったので、本棚の本はそのままにしました。本当に0冊になった時は「Kindleから読み込む」で空にできます');
});

test('the refresh button cannot be pressed again while the stores are being read', async () => {
  let answer;
  const { app, calls } = await kindleAndKoboShelf({ collect_from_store: () => new Promise((resolve) => (answer = resolve)) });
  await app.click('button.refresh-list');
  await app.pause();
  assert.equal(app.doc.querySelector('button.refresh-list').disabled, true);
  assert.equal(app.text('.notice'), 'Kindleの本棚を読み込んでいます…');
  await app.click('button.refresh-list');
  await app.pause();
  assert.equal(calls.filter((c) => c.command === 'collect_from_store').length, 1);
  answer(kindleBook);
});

test('the refresh button is not offered while the shelf is empty', async () => {
  const app = await openApp({ tauri: fakeTauri([]) });
  assert.equal(app.all('button.refresh-list').length, 0);
});

test('a store that cannot be read stops the refresh and says why', async () => {
  const { app } = await desktopWithKindleShelf({ collect_from_store: () => Promise.reject('開いた窓でKindleにログインしてください') });
  await app.click('button.refresh-list');
  await app.pause();
  assert.equal(app.text('.notice'), 'Kindleで止まりました。開いた窓でKindleにログインしてください');
  assert.ok(app.doc.querySelector('.notice').classList.contains('notice-error'));
  assert.equal(app.doc.querySelector('button.refresh-list').disabled, false);
  assert.deepEqual(app.titles(), ['架空の本']);
});

test('the Kobo reader is prepared in the background only when the shelf has Kobo books', async () => {
  const kindleOnly = await desktopWithKindleShelf({});
  kindleOnly.timers().filter((t) => !t.every && t.ms === 3000).forEach((t) => t.fn());
  await kindleOnly.app.pause();
  assert.equal(kindleOnly.calls.filter((c) => c.command === 'prepare_reader').length, 0);

  const calls = [];
  const saved = await openApp({ tauri: fakeTauri([], { collect_from_store: koboBook }) });
  await saved.click('button.store-collect[data-store="kobo"]');
  await saved.pause();
  const app = await openApp({
    storage: { 'hondana.library.v1': saved.window.localStorage.getItem('hondana.library.v1') },
    tauri: fakeTauri(calls, {}),
  });
  app.timers.filter((t) => !t.every && t.ms === 3000).forEach((t) => t.fn());
  await app.pause();
  assert.equal(calls.filter((c) => c.command === 'prepare_reader').length, 1);
});

test('the saving switch says what happened in terms of this computer', async () => {
  const app = await openApp({ tauri: fakeTauri([], { collect_from_store: kindleBook }) });
  await app.click('button.store-collect[data-store="kindle"]');
  await app.pause();
  await app.check('input.persist', false);
  assert.equal(app.text('.notice'), 'このパソコンの保存データを消しました');
  await app.check('input.persist', true);
  assert.equal(app.text('.notice'), 'このパソコンに保存します');
});

const hontoBooks = JSON.stringify({
  format: 'hondana-import', version: 1, store: 'honto',
  items: [{ id: '11111111', title: 'あ・先の本' }, { id: '22222222', title: 'い・後の本' }],
});

test('a honto book opens in the honto reader and then comes first on the shelf', async () => {
  const calls = [];
  const app = await openApp({ tauri: fakeTauri(calls, { collect_from_store: hontoBooks }) });
  await app.click('button.store-collect[data-store="honto"]');
  await app.pause();
  calls.length = 0;
  assert.deepEqual(app.titles(), ['あ・先の本', 'い・後の本']);
  app.all('.shelf .book .links a')[1].click();
  await app.pause();
  assert.deepEqual(calls, [{ command: 'open_in_reader', args: { store: 'honto', id: '22222222' } }]);
  assert.deepEqual(app.titles(), ['い・後の本', 'あ・先の本']);
  const saved = { 'hondana.library.v1': app.window.localStorage.getItem('hondana.library.v1') };
  const again = await openApp({ storage: saved, tauri: fakeTauri([]) });
  assert.deepEqual(again.titles(), ['い・後の本', 'あ・先の本']);
});

test('a book that did not open keeps its place', async () => {
  const app = await openApp({ tauri: fakeTauri([], { collect_from_store: hontoBooks, open_in_reader: () => Promise.reject('だめ') }) });
  await app.click('button.store-collect[data-store="honto"]');
  await app.pause();
  app.all('.shelf .book .links a')[1].click();
  await app.pause();
  assert.deepEqual(app.titles(), ['あ・先の本', 'い・後の本']);
  assert.equal(app.text('.opening-text'), 'だめ');
});

test('the honto reader is prepared in the background when the shelf has honto books', async () => {
  const saved = await openApp({ tauri: fakeTauri([], { collect_from_store: hontoBooks }) });
  await saved.click('button.store-collect[data-store="honto"]');
  await saved.pause();
  const calls = [];
  const app = await openApp({ storage: { 'hondana.library.v1': saved.window.localStorage.getItem('hondana.library.v1') }, tauri: fakeTauri(calls) });
  app.timers.filter((t) => !t.every && t.ms === 3000).forEach((t) => t.fn());
  await app.pause();
  assert.deepEqual(calls.filter((c) => c.command === 'prepare_reader'), [{ command: 'prepare_reader', args: { store: 'honto' } }]);
});

test('samples are hidden until asked for, and never shown for a book that was bought', async () => {
  const data = koboPayload([
    { id: 'a', title: '架空の漫画 1', authors: '山田' },
    { id: 'b', title: '架空の漫画 1', authors: '山田', sample: true },
    { id: 'c', title: '別の見本', authors: '佐藤', sample: true },
    { id: 'd', title: '架空の雑誌【期間限定無料】', authors: '鈴木' },
  ]);
  const app = await openApp({ tauri: fakeTauri([], { collect_from_store: data }) });
  assert.equal(app.all('.samples-toggle').length, 0);
  await app.click('button.store-collect[data-store="kobo"]');
  await app.pause();
  assert.deepEqual(app.titles(), ['架空の漫画 1']);
  assert.match(app.text('.notice'), /1冊を取り込みました（ほかにサンプル3冊。初めは隠しています）/);
  assert.equal(app.text('.samples-toggle'), 'サンプルも表示 2');
  await app.click('.samples-toggle');
  assert.equal(app.doc.querySelector('.samples-toggle').getAttribute('aria-pressed'), 'true');
  assert.deepEqual([...app.titles()].sort(), ['別の見本', '架空の漫画 1', '架空の雑誌【期間限定無料】'].sort());
  assert.equal(app.all('.shelf .sample-mark').length, 2);
  await app.click('.samples-toggle');
  assert.deepEqual(app.titles(), ['架空の漫画 1']);
});

test('refreshing brings books read elsewhere to the front', async () => {
  const list = (ids) => JSON.stringify({ format: 'hondana-import', version: 1, store: 'kindle', order: 'recent', items: ids.map((n) => ({ asin: `B00000000${n}`, title: `本${n}` })) });
  const saved = await openApp({ tauri: fakeTauri([], { collect_from_store: list([1, 2]) }) });
  await saved.click('button.store-collect[data-store="kindle"]');
  await saved.pause();
  const app = await openApp({
    storage: { 'hondana.library.v1': saved.window.localStorage.getItem('hondana.library.v1') },
    tauri: fakeTauri([], { collect_from_store: list([2, 1]) }),
  });
  assert.deepEqual(app.titles(), ['本1', '本2']);
  await app.click('button.refresh-list');
  await app.pause();
  assert.deepEqual(app.titles(), ['本2', '本1']);
  assert.equal(app.text('.notice'), '一覧を更新しました。増えた本・なくなった本はありませんでした');
});

test('a refresh that started before a book was opened does not undo the opening', async () => {
  const list = JSON.stringify({ format: 'hondana-import', version: 1, store: 'kindle', order: 'recent', items: [1, 2, 3].map((n) => ({ asin: `B00000000${n}`, title: `本${n}` })) });
  let answer;
  let asked = 0;
  const reply = () => (asked++ === 0 ? list : new Promise((resolve) => (answer = resolve)));
  const app = await openApp({ tauri: fakeTauri([], { collect_from_store: reply }) });
  await app.click('button.store-collect[data-store="kindle"]');
  await app.pause();
  await app.click('button.refresh-list');
  await app.pause();
  app.all('.shelf .book .links a')[2].click();
  await app.pause();
  assert.deepEqual(app.titles(), ['本3', '本1', '本2']);
  answer(list);
  await app.pause();
  assert.deepEqual(app.titles(), ['本3', '本1', '本2']);
});
