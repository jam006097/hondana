const test = require('node:test');
const assert = require('node:assert/strict');
const { openApp } = require('./harness.cjs');

const list = (store, items) => JSON.stringify({ format: 'hondana-import', version: 1, store, order: 'recent', items });
const unordered = (store, items) => JSON.stringify({ format: 'hondana-import', version: 1, store, items });
const kindle = (n, title, more = {}) => ({ asin: `B00000000${n}`, title, authors: ['山田'], ...more });
const book = (id, title, more = {}) => ({ id: String(id), title, authors: '山田', ...more });

async function shelfOf(lists, replies = {}) {
  const calls = [];
  const all = { collect_from_store: ({ store }) => lists[store], ...replies };
  const app = await openApp({
    tauri: () => ({
      core: {
        invoke: async (command, args) => {
          calls.push({ command, args: args && { ...args } });
          const reply = all[command];
          return typeof reply === 'function' ? reply(args) : (reply ?? null);
        },
      },
    }),
  });
  for (const store of Object.keys(lists)) {
    await app.click(`button.store-collect[data-store="${store}"]`);
    await app.pause();
  }
  calls.length = 0;
  return { app, calls };
}

async function refreshList(app) {
  await app.click('button.refresh-list');
  for (let i = 0; i < 6; i += 1) await app.pause();
}

async function openTitled(app, title) {
  app.all('.shelf .book a.open-cover')[app.titles().indexOf(title)].click();
  await app.pause();
}

test('a volume opens from inside its series, and the series stays open', async () => {
  const { app, calls } = await shelfOf({ honto: unordered('honto', [book(1, '架空の漫画 1'), book(2, '架空の漫画 2'), book(3, '架空の漫画 3')]) });
  await app.click('.bundle-open');
  await app.pause();
  app.all('.series .book a.open-cover')[1].click();
  await app.pause();
  assert.deepEqual(calls, [{ command: 'open_in_reader', args: { store: 'honto', id: '2' } }]);
  assert.equal(app.all('.series').length, 1);
});

for (const store of ['kindle', 'kobo']) {
  test(`${store}: a store that has not noticed the opening does not take the first place away`, async () => {
    const make = store === 'kindle' ? kindle : book;
    const same = list(store, [make(1, '本A'), make(2, '本B'), make(3, '本C')]);
    const { app } = await shelfOf({ [store]: same });
    await openTitled(app, '本C');
    await refreshList(app);
    assert.deepEqual(app.titles(), ['本C', '本A', '本B']);
  });
}

test('the first list of another store does not take the place of the book just opened', async () => {
  const { app } = await shelfOf(
    { honto: unordered('honto', [book(1, 'ん・最後の本'), book(2, '別の本')]) },
    { collect_from_store: ({ store }) => (store === 'kobo' ? list('kobo', [book('a', 'あ・初めの本')]) : unordered('honto', [book(1, 'ん・最後の本'), book(2, '別の本')])) },
  );
  await openTitled(app, 'ん・最後の本');
  await app.click('button.store-collect[data-store="kobo"]');
  await app.pause();
  assert.deepEqual(app.titles().slice(0, 2), ['ん・最後の本', 'あ・初めの本']);
});

test('with a store chosen, the cover opens the copy of that store', async () => {
  const { app, calls } = await shelfOf({ kindle: list('kindle', [kindle(1, '両方の本')]), kobo: list('kobo', [book('x', '両方の本')]) });
  await app.click('.store-chip[data-store="kobo"]');
  await app.click('.shelf .book a.open-cover');
  await app.pause();
  assert.deepEqual(calls[0], { command: 'open_in_reader', args: { store: 'kobo', id: 'x' } });
});

test('bought books whose titles mention free or sample things stay on the shelf', async () => {
  const titles = ['架空の言語入門【サンプルコードつき】', '架空の言語入門（サンプルコード対応）', 'はじめての架空計算（無料アプリで始める）', '架空の試験対策［無料動画つき］', '架空の全集（立ち読み厳禁）'];
  const { app } = await shelfOf({ kobo: list('kobo', titles.map((title, i) => book(`a${i}`, title, { authors: `著者${i}`, sample: false }))) });
  assert.deepEqual(app.titles(), titles);
});

test('showing samples never puts one beside the same bought book', async () => {
  for (const sample of [book('s', '架空の漫画 1 試し読み版'), book('s', '架空の漫画 1 立ち読み版'), book('s', '架空の漫画 1', { authors: '', sample: true })]) {
    const { app } = await shelfOf({ kobo: list('kobo', [book('a', '架空の漫画 1'), sample, book('t', '単独の見本', { sample: true, authors: '佐藤' })]) });
    await app.click('.samples-toggle');
    assert.deepEqual(app.titles().sort(), ['単独の見本', '架空の漫画 1'].sort(), sample.title);
  }
});

test('samples answer to the search and hide again with the button', async () => {
  const { app } = await shelfOf({ kobo: list('kobo', [book('a', '買った本'), book('s', '単独の見本', { sample: true })]) });
  assert.deepEqual(app.titles(), ['買った本']);
  await app.click('.samples-toggle');
  await app.input('input[type=search]', '見本');
  assert.deepEqual(app.titles(), ['単独の見本']);
  await app.click('.samples-toggle');
  assert.deepEqual(app.titles(), []);
});

test('a login that ran out is told, and the book can be pressed again', async () => {
  const { app, calls } = await shelfOf({ honto: unordered('honto', [book(1, '本1')]) }, { open_in_reader: () => Promise.reject('ログインしてください') });
  for (let i = 0; i < 2; i += 1) {
    await app.click('.shelf .book a.open-cover');
    await app.pause();
    assert.match(app.text('.opening'), /ログイン/);
  }
  assert.equal(calls.length, 2);
});

test('a book opened between two refreshes stays first, and new books take the place the store gives', async () => {
  const lists = { kindle: list('kindle', [kindle(1, '本1'), kindle(2, '本2'), kindle(3, '本3')]) };
  const { app } = await shelfOf(lists);
  lists.kindle = list('kindle', [kindle(1, '本1'), kindle(9, '新刊'), kindle(2, '本2'), kindle(3, '本3')]);
  await refreshList(app);
  await openTitled(app, '本3');
  lists.kindle = list('kindle', [kindle(3, '本3'), kindle(1, '本1'), kindle(9, '新刊'), kindle(2, '本2')]);
  await refreshList(app);
  assert.deepEqual(app.titles(), ['本3', '本1', '新刊', '本2']);
});

test('the order survives closing and opening the app', async () => {
  const lists = { kindle: list('kindle', [kindle(1, 'K1'), kindle(2, 'K2'), kindle(3, 'K3')]), kobo: list('kobo', [book('a', 'R1'), book('b', 'R2')]) };
  const { app } = await shelfOf(lists);
  await openTitled(app, 'K3');
  await openTitled(app, 'R2');
  const before = app.titles();
  assert.deepEqual(before.slice(0, 2), ['R2', 'K3']);
  const saved = app.window.localStorage.getItem('hondana.library.v1');
  const again = await openApp({ storage: { 'hondana.library.v1': saved } });
  assert.deepEqual(again.titles(), before);
});

test('a refresh that returns after the shelf was cleared does not bring the books back', async () => {
  let answer;
  const lists = { kindle: list('kindle', [kindle(1, '本1')]) };
  const { app } = await shelfOf(lists);
  lists.kindle = new Promise((resolve) => (answer = resolve));
  await app.click('button.refresh-list');
  await app.pause();
  await app.click('button.danger');
  await app.click('button.danger');
  await app.pause();
  assert.deepEqual(app.titles(), []);
  answer(list('kindle', [kindle(1, '本1')]));
  await app.pause();
  await app.pause();
  assert.deepEqual(app.titles(), []);
});
