import assert from 'node:assert/strict';
import test from 'node:test';
import { kindleBook, listOf, recentListOf } from './books.ts';
import type { App } from './harness.ts';
import { openApp } from './harness.ts';
import { declarationOf } from './style-rules.ts';

const TILES =
  '.recent-row a.open-cover, .shelf a.open-cover, .shelf .bundle-open';
const COLUMNS = 3;
const SEARCH = 'input[type="search"]';

const SIX_BOOKS = listOf(
  'kindle',
  [1, 2, 3, 4, 5, 6].map((n) =>
    kindleBook(n, `架空の本${String(n)}`, { authors: [`作者${String(n)}`] }),
  ),
);

const SERIES = listOf('kindle', [
  kindleBook(1, '架空の旅（１）'),
  kindleBook(2, '架空の旅（２）'),
  kindleBook(3, '架空の旅（３）'),
]);

interface Keys {
  meta?: boolean;
  ctrl?: boolean;
  shift?: boolean;
  composing?: boolean;
}

function layOutInGrid(app: App): void {
  const { HTMLElement } = app.fake.window;
  HTMLElement.prototype.getBoundingClientRect = function place() {
    const shown = app.all(TILES).filter((tile) => !tile.closest('[hidden]'));
    const n = shown.findIndex((tile) => this.contains(tile));
    const left = (n % COLUMNS) * 150;
    const top = Math.floor(n / COLUMNS) * 300;
    const box = { x: left, y: top, width: 140, height: 280 };
    const edges = { left, top, right: left + 140, bottom: top + 280 };
    return { ...box, ...edges, toJSON: () => box };
  };
}

async function shelfOf(list: string, grouping = 'none'): Promise<App> {
  const app = await openApp();
  await app.collect('kindle', list);
  await app.choose('select.grouping', grouping);
  layOutInGrid(app);
  return app;
}

async function press(app: App, key: string, keys: Keys = {}) {
  const { document, KeyboardEvent } = app.fake.window;
  const target = document.activeElement ?? document.body;
  const event = new KeyboardEvent('keydown', {
    key,
    bubbles: true,
    cancelable: true,
    metaKey: keys.meta ?? false,
    ctrlKey: keys.ctrl ?? false,
    shiftKey: keys.shift ?? false,
    isComposing: keys.composing ?? false,
  });
  target.dispatchEvent(event);
  await app.settle();
  return event.defaultPrevented;
}

function chosenTitle(app: App): string | undefined {
  const focused = app.document.activeElement;
  return focused?.closest('.book')?.querySelector('.title')?.textContent;
}

test('command F moves to the search field', async () => {
  const app = await shelfOf(SIX_BOOKS);
  assert.equal(await press(app, 'f', { meta: true }), true);
  assert.equal(app.document.activeElement, app.one(SEARCH));
});

test('control F in the search field keeps moving the cursor', async () => {
  const app = await shelfOf(SIX_BOOKS);
  app.one(SEARCH).focus();
  assert.equal(await press(app, 'f', { ctrl: true }), false);
  assert.equal(await press(app, 'f', { meta: true, ctrl: true }), false);
});

test('shift with an arrow is left alone', async () => {
  const app = await shelfOf(SIX_BOOKS);
  assert.equal(await press(app, 'ArrowDown', { shift: true }), false);
  assert.equal(chosenTitle(app), undefined);
});

test('the recently opened row is reached first', async () => {
  const app = await openApp();
  const books = [1, 2].map((n) => kindleBook(n, `架空の近作${String(n)}`));
  await app.collect('kindle', recentListOf('kindle', books));
  layOutInGrid(app);
  await press(app, 'ArrowDown');
  const chosen = app.document.activeElement;
  assert.ok(chosen?.closest('.recent-row'), chosen?.outerHTML);
  assert.equal(chosenTitle(app), '架空の近作1');
});

test('command F inside a series goes back to the shelf first', async () => {
  const app = await shelfOf(SERIES, 'series');
  await app.click('.bundle-open');
  await press(app, 'f', { meta: true });
  await app.until(() => app.document.activeElement === app.one(SEARCH));
  assert.equal(app.is('.browse', '[hidden]'), false);
});

test('an arrow with nothing chosen chooses the first book', async () => {
  const app = await shelfOf(SIX_BOOKS);
  assert.equal(await press(app, 'ArrowRight'), true);
  assert.equal(chosenTitle(app), '架空の本1');
});

test('arrows move to the next book and the row below', async () => {
  const app = await shelfOf(SIX_BOOKS);
  const walk = ['ArrowDown', 'ArrowRight', 'ArrowDown', 'ArrowLeft'];
  const seen = [];
  for (const key of walk) {
    await press(app, key);
    seen.push(chosenTitle(app));
  }
  assert.deepEqual(seen, ['架空の本1', '架空の本2', '架空の本5', '架空の本4']);
  await press(app, 'ArrowUp');
  assert.equal(chosenTitle(app), '架空の本1');
});

test('an arrow at the edge keeps the chosen book', async () => {
  const app = await shelfOf(SIX_BOOKS);
  await press(app, 'ArrowRight');
  await press(app, 'ArrowUp');
  await press(app, 'ArrowLeft');
  assert.equal(chosenTitle(app), '架空の本1');
});

test('typing in the search field keeps its arrows and keys', async () => {
  const app = await shelfOf(SIX_BOOKS);
  const search = app.one(SEARCH);
  search.focus();
  for (const key of ['ArrowDown', 'ArrowLeft', 'Enter']) {
    assert.equal(await press(app, key), false);
  }
  assert.equal(app.document.activeElement, search);
  assert.equal(app.fake.calls.length, 0);
});

test('while Japanese is being converted nothing is taken', async () => {
  const app = await shelfOf(SIX_BOOKS);
  app.one(SEARCH).focus();
  assert.equal(await press(app, 'f', { meta: true, composing: true }), false);
  app.document.body.focus();
  assert.equal(await press(app, 'ArrowDown', { composing: true }), false);
  assert.equal(chosenTitle(app), undefined);
});

test('the menus and the store buttons keep their arrows', async () => {
  const app = await shelfOf(SIX_BOOKS);
  app.one('select.sort').focus();
  assert.equal(await press(app, 'ArrowDown'), false);
  app.one('.shelf .book .links a').focus();
  assert.equal(await press(app, 'ArrowRight'), false);
  assert.equal(chosenTitle(app), '架空の本1');
});

test('inside a series the arrows choose the volumes', async () => {
  const app = await shelfOf(SERIES, 'series');
  await app.click('.bundle-open');
  await press(app, 'ArrowRight');
  assert.equal(chosenTitle(app), '架空の旅（１）');
  await press(app, 'ArrowRight');
  assert.equal(chosenTitle(app), '架空の旅（２）');
});

test('the chosen book has a visible ring and stays clear of the bar', () => {
  for (const tile of ['.open-cover', '.bundle-open']) {
    const ring = declarationOf(`${tile}:focus-visible`, 'outline');
    assert.match(ring ?? '', /solid/, tile);
    const margin = declarationOf(tile, 'scroll-margin');
    assert.ok(margin, `${tile} の scroll-margin`);
  }
});
