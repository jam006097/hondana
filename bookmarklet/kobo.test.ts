import assert from 'node:assert/strict';
import test from 'node:test';
import { collectKobo, koboSpec } from './kobo.ts';
import { LoginNeeded } from './page.ts';
import { fieldOf } from './testing.ts';

const COVER = 'https://tshop.r10s.jp/x.jpg';
const FULL_BOOK = {
  productId: 'a1b2c3',
  title: '架空の本 第1巻',
  contributors: '山田 太郎／佐藤 花子',
  imageUrl: COVER,
  isbn: 'ignored',
};

function listOf(items: object[], endNum: number, sumCount: number) {
  return { result: { items, meta: { endNum, sumCount } } };
}

function koboStore(...replies: unknown[]) {
  const asked: URLSearchParams[] = [];
  const fetchJson = (path: string) => {
    assert.ok(path.startsWith('/e-book/kobo/library/web-api?'));
    asked.push(new URLSearchParams(path.split('?')[1]));
    return Promise.resolve(replies[asked.length - 1]);
  };
  return { page: { fetchJson }, asked };
}

const asks = (asked: URLSearchParams[], name: string) =>
  asked.map((params) => params.get(name));

test('reads every page of the library until the last item', async () => {
  const second = { productId: 'g7h8i9', title: '別の架空の本' };
  const { page, asked } = koboStore(
    listOf([FULL_BOOK], 1, 2),
    listOf([second], 2, 2),
  );
  const { items } = await collectKobo(page);
  assert.deepEqual(fieldOf(items, 'id'), ['a1b2c3', 'g7h8i9']);
  assert.deepEqual(asks(asked, 'sort'), ['2', '2']);
  assert.deepEqual(asks(asked, 'pn'), ['1', '2']);
  assert.deepEqual(asks(asked, 'pc'), ['100', '100']);
});

test('keeps only what the shelf shows', async () => {
  const { page } = koboStore(listOf([FULL_BOOK], 1, 1));
  assert.deepEqual((await collectKobo(page)).items, [
    {
      id: 'a1b2c3',
      title: '架空の本 第1巻',
      authors: '山田 太郎／佐藤 花子',
      coverUrl: COVER,
      sample: false,
    },
  ]);
});

test('stops when the list has no items or no count', async () => {
  const uncounted = { result: { items: [FULL_BOOK] } };
  for (const reply of [listOf([], 0, 9), uncounted]) {
    const { page, asked } = koboStore(reply);
    await collectKobo(page);
    assert.equal(asked.length, 1);
  }
});

test('an answer that is no list is an error, not an empty shelf', async () => {
  for (const reply of [
    null,
    {},
    { result: null },
    { result: { items: null } },
  ]) {
    await assert.rejects(
      collectKobo(koboStore(reply).page),
      /読めませんでした/,
    );
  }
});

test('a login that ran out is no empty library', async () => {
  const signedOut = { result: { items: null, resultStatus: '01' } };
  await assert.rejects(collectKobo(koboStore(signedOut).page), LoginNeeded);
});

test('asks for the most recently viewed books first', async () => {
  const { page, asked } = koboStore(listOf([FULL_BOOK], 1, 1));
  assert.equal((await collectKobo(page)).order, 'recent');
  assert.deepEqual(asks(asked, 'sort'), ['2']);
});

test('works only on the Kobo library page', () => {
  const { page } = koboStore();
  const on = (hostname: string, pathname: string) =>
    koboSpec.isLibraryPage({ ...page, hostname, pathname });
  assert.equal(on('books.rakuten.co.jp', '/e-book/kobo/library/'), true);
  assert.equal(on('books.rakuten.co.jp', '/rk/a1b2c3/'), false);
  assert.equal(on('evil.example', '/e-book/kobo/library/'), false);
});

test('reads previews in the same list and marks them', async () => {
  const flags = ['0', '1', 1];
  const books = flags.map((previewFlg) => ({ title: '本', previewFlg }));
  const { page, asked } = koboStore(listOf(books, 3, 3));
  const { items } = await collectKobo(page);
  assert.deepEqual(fieldOf(items, 'sample'), [false, true, true]);
  assert.deepEqual(asks(asked, 'pv'), ['0']);
});
