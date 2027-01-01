import assert from 'node:assert/strict';
import test from 'node:test';
import { collectKindle, kindleSpec } from './shelf.ts';
import { LoginNeeded } from '../../shared/page.ts';
import { fieldOf } from '../../shared/testing.ts';

const READER = 'https://read.amazon.co.jp/?asin=B000000001';
const FIRST = {
  itemsList: [{ asin: 'B000000001', title: '一冊目', webReaderUrl: READER }],
  paginationToken: 't2',
};
const SECOND = {
  itemsList: [{ asin: 'B000000002', title: '二冊目', extra: 'x' }],
};

function kindleStore() {
  const asked: string[] = [];
  const fetchJson = (path: string) => {
    asked.push(path);
    const isSecond = path.includes('paginationToken=t2');
    return Promise.resolve(isSecond ? SECOND : FIRST);
  };
  return { page: { fetchJson }, asked };
}

const answering = (reply: unknown) => ({
  fetchJson: () => Promise.resolve(reply),
});

test('collects every page into one list', async () => {
  const { page, asked } = kindleStore();
  const { format, store, items } = await collectKindle(page);
  assert.equal(asked.length, 2);
  assert.deepEqual([format, store], ['hondana-import', 'kindle']);
  assert.deepEqual(fieldOf(items, 'title'), ['一冊目', '二冊目']);
  assert.deepEqual(fieldOf(items, 'readerUrl'), [READER, undefined]);
});

test('works only on the Kindle library host', () => {
  const { page } = kindleStore();
  const on = (hostname: string) =>
    kindleSpec.isLibraryPage({ ...page, hostname });
  assert.equal(on('read.amazon.co.jp'), true);
  assert.equal(on('www.amazon.co.jp'), false);
});

test('a failed request is passed on to the caller', async () => {
  const fetchJson = () => Promise.reject(new Error('HTTP 403'));
  await assert.rejects(collectKindle({ fetchJson }), /HTTP 403/);
});

test('an answer that is no list is an error, not an empty shelf', async () => {
  const noList = { itemsList: { a: 1 } };
  const oddToken = { itemsList: [], paginationToken: 7 };
  for (const reply of [null, {}, noList, oddToken]) {
    await assert.rejects(
      collectKindle(answering(reply)),
      /返事を読めませんでした/,
    );
  }
});

test('a login that runs out halfway keeps no half list', async () => {
  const fetchJson = (path: string) =>
    path.includes('paginationToken')
      ? Promise.reject(new LoginNeeded())
      : Promise.resolve(FIRST);
  await assert.rejects(collectKindle({ fetchJson }), LoginNeeded);
});

test('an entry that is no book is passed on to be counted', async () => {
  const itemsList = [null, { title: '架空の本' }];
  const { items } = await collectKindle(answering({ itemsList }));
  assert.deepEqual(fieldOf(items, 'title'), [undefined, '架空の本']);
});

test('asks for the most recently opened books first', async () => {
  const { page, asked } = kindleStore();
  assert.equal((await collectKindle(page)).order, 'recent');
  assert.ok(asked.every((path) => path.includes('sortType=recency')));
});

test('never carries order or account details', async () => {
  const secret = {
    orderId: 'D01-0000000',
    purchaseDate: '2026-01-01',
    customerEmail: 'someone@example.com',
  };
  const book = { asin: 'B000000003', title: '架空の本', ...secret };
  const { items } = await collectKindle(answering({ itemsList: [book] }));
  assert.deepEqual(Object.keys(items[0] ?? {}).sort(), [
    'asin',
    'authors',
    'percentageRead',
    'productUrl',
    'readerUrl',
    'sample',
    'title',
  ]);
  const sent = JSON.stringify(items);
  assert.ok(Object.values(secret).every((value) => !sent.includes(value)));
});

test('a sample is marked and a bought book is not', async () => {
  const itemsList = [
    { title: '買った本', resourceType: 'EBOOK', originType: 'PURCHASE' },
    { title: '見本', resourceType: 'EBOOK_SAMPLE' },
    { title: '印の無い本' },
  ];
  const { items } = await collectKindle(answering({ itemsList }));
  assert.deepEqual(fieldOf(items, 'sample'), [false, true, false]);
});

test('a list that never ends is not taken as the whole shelf', async () => {
  let asked = 0;
  const reply = { itemsList: [{}], paginationToken: 'again' };
  const fetchJson = () => {
    asked += 1;
    return Promise.resolve(reply);
  };
  await assert.rejects(collectKindle({ fetchJson }), /途中までしか/);
  assert.equal(asked, 400);
});
