import assert from 'node:assert/strict';
import test from 'node:test';
import { findKoboReader } from './kobo-reader.ts';

const LINK = 'https://authorize.kobo.com/authdreferral?id=x';

function koboLibrary(reply: unknown) {
  const asked: { path: string; body: object }[] = [];
  const postJson = (path: string, body: object) => {
    asked.push({ path, body });
    return Promise.resolve(reply);
  };
  return { page: { postJson }, asked };
}

test('the library page asks for the reader of that book', async () => {
  const result = { resultCode: '00', url: LINK };
  const { page, asked } = koboLibrary({ result });
  assert.deepEqual(await findKoboReader(page, 'abc123'), { link: LINK });
  const path = '/e-book/kobo/library/web-api/webreaderAuthLink';
  assert.deepEqual(asked, [{ path, body: { productId: 'abc123' } }]);
});

test('a book the browser cannot show points to the app', async () => {
  const replies = [
    { result: { resultStatus: '01' } },
    { result: { resultCode: '01', url: LINK } },
    { result: { resultCode: '00', url: 'https://evil.example/' } },
    {},
    null,
  ];
  for (const reply of replies) {
    const { page } = koboLibrary(reply);
    const finding = await findKoboReader(page, 'abc123');
    assert.ok('reason' in finding);
    assert.match(finding.reason, /楽天Koboのアプリで読んでください/);
  }
});
