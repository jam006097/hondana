import assert from 'node:assert/strict';
import test from 'node:test';
import type { ProbeSlot } from './desktop.ts';
import type { Finding } from './open-book.ts';
import { officialLink, openBook } from './open-book.ts';
import { LoginNeeded } from './page.ts';

const READER = 'https://readnow.kobo.com/book';

async function opening(find: () => Promise<Finding>) {
  const slot: ProbeSlot = {};
  const went: string[] = [];
  await openBook(slot, find, (link) => went.push(link));
  return { result: slot.__hondanaDesktopResult, went };
}

test('a found reader is opened and its address is not reported', async () => {
  const seen = await opening(() => Promise.resolve({ link: READER }));
  assert.deepEqual(seen, { result: { state: 'running' }, went: [READER] });
});

test('an expired sign-in is told apart from a failure', async () => {
  const seen = await opening(() => Promise.resolve({ login: true }));
  assert.deepEqual(seen, { result: { state: 'login' }, went: [] });
});

test('being sent away to sign in is told apart as well', async () => {
  const seen = await opening(() => Promise.reject(new LoginNeeded()));
  assert.deepEqual(seen, { result: { state: 'login' }, went: [] });
});

test('a book without a reader is reported with its reason', async () => {
  const reason = '開けませんでした';
  const { result, went } = await opening(() => Promise.resolve({ reason }));
  assert.deepEqual(result, { state: 'failed', message: reason });
  assert.deepEqual(went, []);
});

test('a failed request is reported instead of being lost', async () => {
  const failing = () => Promise.reject(new Error('HTTP 500'));
  const { result } = await opening(failing);
  assert.equal(result?.state, 'failed');
  assert.match(result.message, /HTTP 500/);
});

test('only https links of the official reader are accepted', () => {
  assert.equal(officialLink(READER, '.kobo.com'), READER);
  const refused = [
    'http://readnow.kobo.com/x',
    'https://evil.example/',
    'https://evilkobo.com/',
    'https://readnow.kobo.com.evil.example/',
    'javascript:alert(1)',
    'broken',
    undefined,
  ];
  for (const link of refused) {
    assert.equal(officialLink(link, '.kobo.com'), null, String(link));
  }
});
