import assert from 'node:assert/strict';
import test from 'node:test';
import { book, kindleBook, listOf } from './books.ts';
import type { App } from './harness.ts';
import { openApp } from './harness.ts';

const CONTROLS = 'button, a[href], input, select';

function nameOf(element: Element): string {
  const candidates = [
    element.getAttribute('aria-label'),
    element.textContent,
    element.getAttribute('title'),
    element.closest('label')?.textContent,
  ];
  const named = candidates.map((text) => text?.trim() ?? '');
  return named.find((text) => text !== '') ?? '';
}

async function fullShelf(): Promise<App> {
  const app = await openApp();
  await app.collect(
    'kindle',
    listOf('kindle', [
      kindleBook(1, '架空の旅（１）', { percentageRead: 40 }),
      kindleBook(2, '架空の旅（２）'),
      kindleBook(3, '架空の一冊', { authors: ['架空の作者'] }),
    ]),
  );
  await app.collect(
    'kobo',
    listOf('kobo', [book('k1', '架空の一冊', { authors: '架空の作者' })]),
  );
  return app;
}

test('each cover says which book it opens', async () => {
  const app = await fullShelf();
  await app.choose('select.grouping', 'none');
  const names = app.all('.shelf a.open-cover').map(nameOf);
  assert.equal(names.length, 3);
  assert.ok(
    names.some((name) => name.includes('架空の旅（１）')),
    names[0],
  );
  assert.ok(names.some((name) => name.includes('40%')));
  assert.ok(names.every((name) => name.includes('開く')));
  assert.equal(new Set(names).size, names.length);
});

test('each store button says which book and store it opens', async () => {
  const app = await fullShelf();
  const buttons = app.all('.shelf .book .links a').map(nameOf);
  assert.ok(buttons.includes('架空の一冊を楽天Koboで開く'), buttons.join());
  assert.ok(buttons.includes('架空の一冊をKindleで開く'));
});

test('a series says its name and how many books it holds', async () => {
  const app = await fullShelf();
  const name = nameOf(app.one('.bundle-open'));
  assert.ok(name.startsWith('架空の旅'), name);
  assert.ok(name.includes('2冊'), name);
});

test('every button, link and field has a name', async () => {
  const app = await fullShelf();
  await app.click('button[data-help="open-book"]');
  const unnamed = app
    .all(CONTROLS)
    .filter((element) => nameOf(element) === '')
    .map((element) => element.outerHTML.slice(0, 80));
  assert.deepEqual(unnamed, []);
});
