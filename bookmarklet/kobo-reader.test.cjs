const test = require('node:test');
const assert = require('node:assert/strict');
const { hondanaOpenKoboBook } = require('./kobo-reader.js');
const { hondanaDesktopProbe } = require('./desktop.js');

const READER = 'https://authorize.kobo.com/authdreferral?id=x';

function readerEnv(reply) {
  const env = { asked: [], visited: [] };
  env.postJson = async (path, body) => {
    env.asked.push({ path, body });
    return typeof reply === 'function' ? reply() : reply;
  };
  env.go = (url) => env.visited.push(url);
  return env;
}

test('the library page itself fetches the reader link of that book and moves there', async () => {
  const env = readerEnv({ result: { resultCode: '00', url: READER } });
  const page = {};
  assert.equal(await hondanaOpenKoboBook(page, env, 'abc123'), 'opened');
  assert.deepEqual(env.asked, [{ path: '/e-book/kobo/library/web-api/webreaderAuthLink', body: { productId: 'abc123' } }]);
  assert.deepEqual(env.visited, [READER]);
  assert.equal(hondanaDesktopProbe(page).includes('authorize.kobo.com'), false);
});

test('a book the browser cannot show is reported and nothing is opened', async () => {
  for (const reply of [{ result: { resultStatus: '01' } }, { result: { resultCode: '01', url: READER } }, {}, null]) {
    const env = readerEnv(reply);
    const page = {};
    assert.equal(await hondanaOpenKoboBook(page, env, 'abc123'), 'failed');
    assert.deepEqual(env.visited, []);
    const probe = JSON.parse(hondanaDesktopProbe(page));
    assert.equal(probe.state, 'failed');
    assert.match(probe.message, /楽天Koboのアプリで読んでください/);
  }
});

test('a link that is not the Kobo reader is never opened', async () => {
  for (const url of ['http://authorize.kobo.com/x', 'https://evil.example/', 'https://evilkobo.com/', 'javascript:alert(1)', 'broken']) {
    const env = readerEnv({ result: { resultCode: '00', url } });
    assert.equal(await hondanaOpenKoboBook({}, env, 'abc123'), 'failed');
    assert.deepEqual(env.visited, []);
  }
});

test('a failed request is reported instead of being lost', async () => {
  const env = readerEnv(() => { throw new Error('HTTP 500'); });
  const page = {};
  assert.equal(await hondanaOpenKoboBook(page, env, 'abc123'), 'failed');
  assert.match(JSON.parse(hondanaDesktopProbe(page)).message, /HTTP 500/);
});
