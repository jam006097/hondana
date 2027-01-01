import assert from 'node:assert/strict';
import test from 'node:test';
import { JSDOM } from 'jsdom';
import { readerLook } from './reader-look.ts';

interface Look {
  origin: string;
  path: string;
  drawn: number;
  text: number;
}

const BOOK = 'https://viewer.example/book/7?id=1';

function look(html: string, frame = ''): Look {
  const { window } = new JSDOM(`<body>${html}</body>`, { url: BOOK });
  const inner = window.document.querySelector('iframe')?.contentDocument;
  inner?.body.insertAdjacentHTML('beforeend', frame);
  return JSON.parse(readerLook(window.document, window.location)) as Look;
}

test('a blank page or a small icon is not a drawn page', () => {
  assert.equal(look('').drawn, 0);
  assert.equal(look('<canvas width="20" height="20"></canvas>').drawn, 0);
});

test('a page counts as drawn from 200 by 200 on', () => {
  const square = (side: number) => {
    const size = `width="${String(side)}" height="${String(side)}"`;
    return look(`<canvas ${size}></canvas>`).drawn;
  };
  assert.deepEqual([square(199), square(200)], [0, 1]);
});

test('a large canvas is a drawn page, also inside a frame', () => {
  const canvas = '<canvas width="800" height="1200"></canvas>';
  assert.equal(look(canvas).drawn, 1);
  assert.equal(look('<iframe></iframe>', canvas).drawn, 1);
});

test('a page of another site inside a frame is passed over', () => {
  const { window } = new JSDOM('<iframe></iframe>', { url: BOOK });
  const frame = window.document.querySelector('iframe');
  assert.ok(frame);
  Object.defineProperty(frame, 'contentDocument', {
    get: () => {
      throw new Error('blocked');
    },
  });
  const seen = readerLook(window.document, window.location);
  assert.equal((JSON.parse(seen) as Look).drawn, 0);
});

test('a page that has no body yet has nothing drawn', () => {
  const { window } = new JSDOM('', { url: BOOK });
  window.document.querySelector('body')?.remove();
  const seen = readerLook(window.document, window.location);
  assert.equal((JSON.parse(seen) as Look).text, 0);
});

test('the look tells only the first part of the place', () => {
  const seen = look('<p> 本文\n </p> ');
  assert.equal(seen.origin + seen.path, 'https://viewer.example/book');
  assert.equal(seen.text, 2);
});
