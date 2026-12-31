const test = require('node:test');
const assert = require('node:assert/strict');
const { JSDOM } = require('jsdom');
const { hondanaOpenHontoBook } = require('./honto-reader.js');

const READER = 'https://bs.web-viewer.honto.jp/viewer/index.php?param=x';
const SHELF_SCRIPT =
  '<script>Honto.Common.Ajax.blockData["aaa1111"] = {"blockId":11111111,"className":"Etc.HeaderPc"};\nHonto.Common.Ajax.blockData["bbb2222"] = {"blockId":22222222,"className":"MemDisplayMyBookShelfListPc"};</script>';

const documentOf = (html) => new JSDOM(`<!DOCTYPE html>${html}`).window.document;

function fakeEnv({ open = SHELF_SCRIPT, shelf = SHELF_SCRIPT, path = '/my/shelf.html', replies = [JSON.stringify({ url: READER })] }) {
  const calls = { posted: [], fetched: [], went: [] };
  const env = {
    document: documentOf(open),
    fetchPage: async (asked) => {
      calls.fetched.push(asked);
      return { path, document: documentOf(shelf) };
    },
    postForm: async (asked, fields) => {
      calls.posted.push({ asked, fields });
      return replies[Math.min(calls.posted.length, replies.length) - 1];
    },
    go: (url) => calls.went.push(url),
  };
  return { env, calls };
}

test('asks honto for the reader of that book from the open shelf and moves there', async () => {
  const { env, calls } = fakeEnv({});
  const page = {};
  assert.equal(await hondanaOpenHontoBook(page, env, '12345678'), 'opened');
  assert.deepEqual(calls.went, [READER]);
  assert.deepEqual(calls.fetched, []);
  assert.deepEqual(calls.posted, [
    {
      asked: '/view_interface.php',
      fields: { browserViewer: '1', prdId: '12345678', isPart: 'true', noResponse: 'false', blockId: '22222222', className: 'MemDisplayMyBookShelfListPc' },
    },
  ]);
});

test('from another honto page it reads the shelf page first', async () => {
  const { env, calls } = fakeEnv({ open: '<p>トップ</p>' });
  assert.equal(await hondanaOpenHontoBook({}, env, '1'), 'opened');
  assert.deepEqual(calls.fetched, ['/my/shelf.html']);
});

test('an expired sign-in is told apart from a book that cannot be read', async () => {
  const page = {};
  const { env, calls } = fakeEnv({ replies: ['<!DOCTYPE html>'], shelf: '<form>会員ID</form>', path: '/reg/login.html' });
  assert.equal(await hondanaOpenHontoBook(page, env, '1'), 'login');
  assert.deepEqual(page.__hondanaDesktopResult, { state: 'login' });
  assert.deepEqual(calls.went, []);
});

test('a book honto gives no reader for is reported and nothing is opened', async () => {
  for (const reply of ['{}', '', 'null', '<p>エラー</p>']) {
    const page = {};
    const { env, calls } = fakeEnv({ replies: [reply] });
    assert.equal(await hondanaOpenHontoBook(page, env, '1'), 'failed');
    assert.match(page.__hondanaDesktopResult.message, /hontoのアプリで読んでください/);
    assert.deepEqual(calls.went, []);
  }
});

test('a link that is not the honto reader is never opened', async () => {
  for (const url of ['https://evil.example/', 'http://bs.web-viewer.honto.jp/', 'https://evilweb-viewer.honto.jp.evil.example/', 'javascript:alert(1)']) {
    const { env, calls } = fakeEnv({ replies: [JSON.stringify({ url })] });
    assert.equal(await hondanaOpenHontoBook({}, env, '1'), 'failed', url);
    assert.deepEqual(calls.went, [], url);
  }
});

test('a failed request is reported instead of being lost', async () => {
  const page = {};
  const { env } = fakeEnv({});
  env.postForm = async () => {
    throw new Error('Load failed');
  };
  assert.equal(await hondanaOpenHontoBook(page, env, '1'), 'failed');
  assert.match(page.__hondanaDesktopResult.message, /Load failed/);
});
