import assert from 'node:assert/strict';
import test from 'node:test';
import { kindleBook, listOf, recentListOf } from './books.ts';
import { openApp } from './harness.ts';

const NEXT = '.bundle-next';
const READER = 'https://read.amazon.co.jp/kindle-library/manga-wr';
const trip = (n: number, more: object = {}) =>
  kindleBook(n, `架空の旅（${String(n)}）`, {
    authors: ['山田'],
    readerUrl: `${READER}/B00000000${String(n)}`,
    ...more,
  });

async function tripShelf(list: string) {
  const app = await openApp();
  await app.collect('kindle', list);
  return app;
}

test('nothing is offered before a volume was opened', async () => {
  const app = await tripShelf(listOf('kindle', [trip(1), trip(2)]));
  app.nothingShown(NEXT);
});

test('the tile offers the volume after the last one opened', async () => {
  const app = await tripShelf(recentListOf('kindle', [trip(1), trip(2)]));
  assert.equal(app.text(`.bundle ${NEXT}`), '2巻を開く');
  const name = app.attribute(`.bundle ${NEXT}`, 'aria-label');
  assert.equal(name, '架空の旅の2巻を開く');
  await app.click(`.bundle ${NEXT}`);
  const opened = app.callsOf('open_kindle_book').map((c) => c.args?.['url']);
  assert.deepEqual(opened, [`${READER}/B000000002`]);
});

test('a volume read partway is offered to go on', async () => {
  const half = [trip(1, { percentageRead: 30 }), trip(2)];
  const app = await tripShelf(recentListOf('kindle', half));
  assert.equal(app.text(`.bundle ${NEXT}`), '1巻の続きを開く');
});

test('the newest volume opened offers nothing more', async () => {
  const app = await tripShelf(recentListOf('kindle', [trip(2), trip(1)]));
  app.nothingShown(NEXT);
});

test('inside the series the same next volume is offered', async () => {
  const app = await tripShelf(recentListOf('kindle', [trip(1), trip(2)]));
  await app.click('.bundle-open');
  assert.equal(app.text(`.series ${NEXT}`), '2巻を開く');
});

test('opening the next volume moves the offer on', async () => {
  const three = [trip(1), trip(2), trip(3)];
  const app = await tripShelf(recentListOf('kindle', three));
  await app.click(`.bundle ${NEXT}`);
  await app.until(() => app.text(`.bundle ${NEXT}`) === '3巻を開く');
});
