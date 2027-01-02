import assert from 'node:assert/strict';
import test from 'node:test';
import { kindleBook, listOf } from './books.ts';
import { HAND_KEY, openApp, reopened } from './harness.ts';

type App = Awaited<ReturnType<typeof openApp>>;

const trip = (n: number) =>
  kindleBook(n, `架空の旅（${String(n)}）`, { authors: ['山田'] });
const aside = kindleBook(7, '架空の外伝', { authors: ['佐藤'] });
const THREE = listOf('kindle', [trip(1), trip(2), trip(3)]);

async function editing(list = THREE, app?: App): Promise<App> {
  const shelf = app ?? (await openApp());
  await shelf.collect('kindle', list);
  await shelf.click('.bundle-open');
  await shelf.click('.series .edit-grouping');
  return shelf;
}

async function pick(app: App, ...titles: string[]): Promise<void> {
  for (const title of titles) {
    await app.check(`.series input.pick[aria-label="${title}を選ぶ"]`, true);
  }
}

function bundleNames(app: App): string[] {
  return app.texts('.shelf-panel .bundle .bundle-name');
}

async function backToShelf(app: App): Promise<void> {
  await app.click('.series .back');
}

test('a volume taken out of a series stands alone', async () => {
  const app = await editing();
  await pick(app, '架空の旅（3）');
  await app.click('.series .take-out');
  assert.equal(app.all('.series .book').length, 2);
  await backToShelf(app);
  assert.deepEqual(bundleNames(app), ['架空の旅']);
  assert.ok(app.titles().includes('架空の旅（3）'));
});

test('volumes split off make a series of their own', async () => {
  const four = listOf('kindle', [trip(1), trip(2), trip(3), trip(4)]);
  const app = await editing(four);
  await pick(app, '架空の旅（3）', '架空の旅（4）');
  await app.click('.series .split-off');
  await backToShelf(app);
  assert.deepEqual(bundleNames(app).sort(), ['架空の旅', '架空の旅（その2）']);
});

test('another book can be put into the series', async () => {
  const two = listOf('kindle', [trip(1), trip(2), aside]);
  const app = await editing(two);
  const choices = app.texts('.series select.join-in option');
  assert.deepEqual(choices, ['ほかの本をこのシリーズに入れる', '架空の外伝']);
  await app.choose('.series select.join-in', 'kindle:B000000007');
  assert.equal(app.all('.series .book').length, 3);
  await backToShelf(app);
  assert.equal(app.all('.shelf-panel .bundle').length, 1);
  assert.ok(!app.titles().includes('架空の外伝'));
});

test('undo puts the series back as it was', async () => {
  const app = await editing();
  app.nothingShown('.series .undo-hand');
  await pick(app, '架空の旅（3）');
  await app.click('.series .take-out');
  await app.click('.series .undo-hand');
  assert.equal(app.all('.series .book').length, 3);
  app.nothingShown('.series .undo-hand');
});

test('a hand change stays after the list is refreshed', async () => {
  const app = await editing();
  await pick(app, '架空の旅（3）');
  await app.click('.series .take-out');
  await backToShelf(app);
  await app.refreshList();
  assert.ok(app.titles().includes('架空の旅（3）'));
});

test('hand changes are kept with the shelf, by store ids only', async () => {
  const app = await editing();
  await pick(app, '架空の旅（3）');
  await app.click('.series .take-out');
  const kept = app.saved(HAND_KEY) ?? '';
  assert.doesNotMatch(kept, /架空/);
  const again = await reopened(app);
  assert.ok(again.titles().includes('架空の旅（3）'));
});

test('with saving off, hand changes last only while open', async () => {
  const app = await openApp();
  await app.check('input.persist', false);
  await editing(THREE, app);
  await pick(app, '架空の旅（3）');
  await app.click('.series .take-out');
  assert.equal(app.saved(HAND_KEY), null);
  await backToShelf(app);
  assert.ok(app.titles().includes('架空の旅（3）'));
});

test('settings can undo every hand change at once', async () => {
  const app = await openApp();
  app.nothingShown('button.reset-hand');
  await editing(THREE, app);
  await pick(app, '架空の旅（3）');
  await app.click('.series .take-out');
  await backToShelf(app);
  await app.click('button.reset-hand');
  assert.ok(!app.titles().includes('架空の旅（3）'));
  assert.equal(app.saved(HAND_KEY), null);
  app.nothingShown('button.reset-hand');
});

test('emptying the shelf forgets the hand changes', async () => {
  const app = await editing();
  await pick(app, '架空の旅（3）');
  await app.click('.series .take-out');
  await backToShelf(app);
  await app.click('button.danger');
  await app.click('button.danger');
  assert.equal(app.saved(HAND_KEY), null);
  await app.collect('kindle', THREE);
  assert.equal(app.all('.shelf-panel .bundle').length, 1);
  assert.ok(!app.titles().includes('架空の旅（3）'));
});

test('pressing with nothing picked asks to pick first', async () => {
  const app = await editing();
  await app.click('.series .take-out');
  assert.equal(app.text('.notice'), '先に本を選んでください');
  assert.equal(app.all('.series .book').length, 3);
  assert.equal(app.saved(HAND_KEY), null);
});

test('turning saving off leaves only the switch on this computer', async () => {
  const app = await editing();
  await pick(app, '架空の旅（3）');
  await app.click('.series .take-out');
  await app.choose('select.grouping', 'author');
  await app.check('input.persist', false);
  assert.deepEqual(Object.keys(app.device()), ['hondana.persist']);
});

const MAKE = 'button.edit-shelf-grouping';
const singles = listOf('kindle', [
  kindleBook(7, '架空の朝', { authors: ['佐藤'] }),
  kindleBook(8, '架空の夜', { authors: ['鈴木'] }),
  kindleBook(9, '架空の昼', { authors: ['田中'] }),
]);

async function picking(list: string): Promise<App> {
  const app = await openApp();
  await app.collect('kindle', list);
  await app.click(MAKE);
  return app;
}

async function pickOnShelf(app: App, ...labels: string[]): Promise<void> {
  for (const label of labels) {
    const box = `.shelf-hand input.pick[aria-label="${label}を選ぶ"]`;
    await app.check(box, true);
  }
}

test('single books can be put together as a new series', async () => {
  const app = await picking(singles);
  await pickOnShelf(app, '架空の朝', '架空の夜');
  assert.equal(app.value('.shelf-hand input.new-series-name'), '架空の朝');
  await app.input('.shelf-hand input.new-series-name', '架空の短編');
  await app.click('.shelf-hand button.make-series');
  assert.deepEqual(bundleNames(app), ['架空の短編']);
  assert.deepEqual(app.titles(), ['架空の昼']);
  app.nothingShown('.shelf-hand');
});

test('a series and a book are put together under its name', async () => {
  const app = await picking(listOf('kindle', [trip(1), trip(2), aside]));
  await pickOnShelf(app, '架空の旅（2冊）', '架空の外伝');
  assert.equal(app.value('.shelf-hand input.new-series-name'), '架空の旅');
  await app.click('.shelf-hand button.make-series');
  assert.equal(app.all('.shelf-panel .bundle').length, 1);
  assert.deepEqual(app.titles(), []);
});

test('making a series needs two picks and a name', async () => {
  const app = await picking(singles);
  await pickOnShelf(app, '架空の朝');
  await app.click('.shelf-hand button.make-series');
  assert.equal(app.text('.notice'), '2つ以上選んでください');
  await pickOnShelf(app, '架空の夜');
  await app.input('.shelf-hand input.new-series-name', '  ');
  await app.click('.shelf-hand button.make-series');
  assert.equal(app.text('.notice'), 'シリーズの名前を入れてください');
  assert.deepEqual(bundleNames(app), []);
});
