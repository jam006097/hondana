const test = require('node:test');
const assert = require('node:assert/strict');
const { hondanaCollectWhenAsked } = require('./store-page.js');

function fakePage({ asked = true, collect }) {
  const sent = [];
  const send = async (message) => {
    sent.push(message);
    return message.type === 'ready' ? asked : undefined;
  };
  return { sent, run: () => hondanaCollectWhenAsked({ send, collect, now: () => 7 }) };
}

test('reads nothing unless the app asked for this tab', async () => {
  let reads = 0;
  const page = fakePage({ asked: false, collect: async () => (reads += 1) });
  await page.run();
  assert.equal(reads, 0);
  assert.deepEqual(page.sent, [{ type: 'ready' }]);
});

test('sends the list with a stamp so the same list can be imported twice', async () => {
  const page = fakePage({ collect: async () => ({ store: 'kobo', items: [{ id: 'a1' }] }) });
  await page.run();
  assert.equal(page.sent[1].type, 'collected');
  assert.deepEqual(JSON.parse(page.sent[1].text), { store: 'kobo', items: [{ id: 'a1' }], collectedAt: 7 });
});

test('an empty list is a failure so it never wipes the shelf', async () => {
  const page = fakePage({ collect: async () => ({ store: 'kobo', items: [] }) });
  await page.run();
  assert.deepEqual(page.sent[1], { type: 'failed', reason: '本が見つかりませんでした' });
});

test('reports why the list could not be read', async () => {
  const page = fakePage({
    collect: async () => {
      throw new Error('HTTP 401');
    },
  });
  await page.run();
  assert.deepEqual(page.sent[1], { type: 'failed', reason: 'HTTP 401' });
});
