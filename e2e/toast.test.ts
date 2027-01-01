import assert from 'node:assert/strict';
import test from 'node:test';
import { ONE_KINDLE_BOOK } from './books.ts';
import type { App } from './harness.ts';
import { openApp, refusing } from './harness.ts';

const GOOD_NEWS_STAYS_MS = 8000;
const LOGIN = 'button.store-login[data-store="kindle"]';

async function later(app: App) {
  await app.pass(GOOD_NEWS_STAYS_MS);
}

test('good news floats over the page and goes away by itself', async () => {
  const app = await openApp();
  await app.collect('kindle', ONE_KINDLE_BOOK);
  await app.pass(GOOD_NEWS_STAYS_MS - 1);
  assert.match(app.text('.toasts .notice'), /取り込みました/);
  await app.pass(1);
  assert.equal(app.all('.toast').length, 0);
});

test('a failure stays until it is closed', async () => {
  const replies = { collect_from_store: refusing('つながりません') };
  const app = await openApp({ replies });
  await app.read('kindle');
  await later(app);
  assert.equal(app.text('.toast.failed .notice'), 'つながりません');
  await app.click('.toast button');
  assert.equal(app.all('.toast').length, 0);
});

test('what to do next in the login window stays readable', async () => {
  const app = await openApp();
  await app.click(LOGIN);
  await later(app);
  assert.match(app.text('.notice'), /ログインし/);
});

test('reading shows that it is still going on', async () => {
  const { promise } = Promise.withResolvers<null>();
  const app = await openApp({ replies: { collect_from_store: () => promise } });
  await app.read('kindle');
  await later(app);
  assert.equal(app.all('.toast .spinner').length, 1);
  assert.match(app.text('.notice'), /読み込んでいます/);
});

test('an older timer does not hide newer news', async () => {
  const app = await openApp();
  await app.collect('kindle', ONE_KINDLE_BOOK);
  await app.pass(GOOD_NEWS_STAYS_MS - 1);
  await app.check('input.persist', false);
  await app.pass(1);
  assert.match(app.text('.toast .notice'), /消しました/);
  await app.pass(GOOD_NEWS_STAYS_MS - 1);
  assert.equal(app.all('.toast').length, 0);
});
