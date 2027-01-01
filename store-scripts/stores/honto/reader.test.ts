import assert from 'node:assert/strict';
import test from 'node:test';
import { JSDOM } from 'jsdom';
import { findHontoReader } from './reader.ts';

const LINK = 'https://bs.web-viewer.honto.jp/viewer/index.php?param=x';
const SHELF = `<script>
  Honto.Common.Ajax.blockData["aaa1111"] =
    {"blockId":11111111,"className":"Etc.HeaderPc"};
  Honto.Common.Ajax.blockData["bbb2222"] =
    {"blockId":22222222,"className":"MemDisplayMyBookShelfListPc"};
</script>`;
const FOUND = JSON.stringify({ url: LINK });

interface HontoSite {
  open?: string;
  shelf?: string;
  path?: string;
  reply?: string;
}

const documentOf = (html: string) => new JSDOM(html).window.document;

function hontoSite({ open, shelf, path, reply }: HontoSite = {}) {
  const posted: { asked: string; fields: object }[] = [];
  const fetched: string[] = [];
  const page = {
    document: documentOf(open ?? SHELF),
    fetchPage: (asked: string) => {
      fetched.push(asked);
      const document = documentOf(shelf ?? SHELF);
      return Promise.resolve({ path: path ?? '/my/shelf.html', document });
    },
    postForm: (asked: string, fields: object) => {
      posted.push({ asked, fields });
      return Promise.resolve(reply ?? FOUND);
    },
  };
  return { page, posted, fetched };
}

test('asks for the reader of that book from the open shelf', async () => {
  const { page, posted, fetched } = hontoSite();
  assert.deepEqual(await findHontoReader(page, '12345678'), { link: LINK });
  assert.deepEqual(fetched, []);
  const fields = {
    browserViewer: '1',
    prdId: '12345678',
    isPart: 'true',
    noResponse: 'false',
    blockId: '22222222',
    className: 'MemDisplayMyBookShelfListPc',
  };
  assert.deepEqual(posted, [{ asked: '/view_interface.php', fields }]);
});

test('the shelf block may carry more settings after its name', async () => {
  const more = '"MemDisplayMyBookShelfListPc","params":{"a":{}}}';
  const open = SHELF.replace('"MemDisplayMyBookShelfListPc"}', more);
  const { page, fetched } = hontoSite({ open });
  assert.deepEqual(await findHontoReader(page, '1'), { link: LINK });
  assert.deepEqual(fetched, []);
});

test('from another honto page it reads the shelf first', async () => {
  const { page, fetched } = hontoSite({ open: '<p>トップ</p>' });
  assert.deepEqual(await findHontoReader(page, '1'), { link: LINK });
  assert.deepEqual(fetched, ['/my/shelf.html']);
});

test('an expired sign-in is told apart', async () => {
  const site = { reply: '<html>', shelf: '', path: '/reg/login.html' };
  const { page } = hontoSite(site);
  assert.deepEqual(await findHontoReader(page, '1'), { login: true });
});

test('a book without an official reader points to the app', async () => {
  const evil = JSON.stringify({ url: 'https://evil.example/' });
  for (const reply of ['{}', '', 'null', '<p>エラー</p>', evil]) {
    const finding = await findHontoReader(hontoSite({ reply }).page, '1');
    assert.ok('reason' in finding);
    assert.match(finding.reason, /hontoのアプリで読んでください/);
  }
});

test('a shelf block without a number is no block', async () => {
  const empty = SHELF.replace('22222222', '');
  const site = hontoSite({ open: empty, shelf: empty });
  const finding = await findHontoReader(site.page, '1');
  assert.ok('reason' in finding);
  assert.deepEqual(site.posted, []);
});
