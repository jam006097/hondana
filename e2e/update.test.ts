import assert from 'node:assert/strict';
import test from 'node:test';
import type { Handler } from './fake-window.ts';
import { openApp, refusing } from './harness.ts';

const INSTALL = '.banner button.install-update';
const ROW = '.setting-row.version';
const CHECK = `${ROW} button`;
const STATUS = `${ROW} .version-status`;
const MENU_EVENT = 'check-for-updates';

async function appWithUpdate(install_update: string | Handler = '') {
  const replies = { check_for_update: '0.2.0', install_update };
  const app = await openApp({ replies });
  await app.pause();
  return app;
}

test('checks for a new version once when it starts', async () => {
  const app = await openApp();
  await app.pause();
  assert.deepEqual(app.fake.commands, ['check_for_update']);
  assert.equal(app.all('.update').length, 0);
});

test('a new version is offered with one button', async () => {
  const app = await appWithUpdate();
  assert.equal(app.text('.update p'), '新しい版（0.2.0）があります');
  assert.equal(app.text(INSTALL), '更新して再起動');
});

test('a failed update check stays quiet', async () => {
  const refused = refusing('新しい版を確かめられませんでした');
  const app = await openApp({ replies: { check_for_update: refused } });
  await app.pause();
  assert.equal(app.all('.update').length, 0);
  assert.equal(app.text('.notice'), '');
});

test('updating says the app will restart', async () => {
  const { promise } = Promise.withResolvers<null>();
  const app = await appWithUpdate(() => promise);
  await app.click(INSTALL);
  const asked = app.fake.calls.map((call) => call.command);
  assert.equal(asked.at(-1), 'install_update');
  assert.equal(app.callsOf('install_update').length, 1);
  const updating = '更新しています。終わるとアプリが再起動します…';
  assert.equal(app.text('.notice'), updating);
  assert.ok(app.is(INSTALL, '[disabled]'));
});

test('a failed update can be tried again', async () => {
  const message = '更新できませんでした。時間をおいてもう一度試してください';
  const app = await appWithUpdate(refusing(message));
  await app.click(INSTALL);
  assert.equal(app.text('.notice'), message);
  assert.ok(app.is('.notice', '.notice-error'));
  assert.ok(!app.is(INSTALL, '[disabled]'));
});

test('the settings show the running version and a check button', async () => {
  const app = await openApp();
  assert.equal(app.text(`${ROW} .version-name`), 'バージョン 0.2.1');
  assert.equal(app.text(CHECK), '最新バージョンを確認');
  assert.equal(app.text(STATUS), '');
});

test('checking by hand says when the app is up to date', async () => {
  const app = await openApp();
  await app.click(CHECK);
  assert.equal(app.text(STATUS), 'お使いの版が最新です');
  assert.equal(app.fake.commands.length, 2);
  assert.equal(app.all('.banner').length, 0);
});

test('checking by hand finds a version and updates to it', async () => {
  const { promise } = Promise.withResolvers<null>();
  const app = await openApp({ replies: { install_update: () => promise } });
  app.fake.replies['check_for_update'] = '0.3.0';
  await app.click(CHECK);
  assert.equal(app.text(STATUS), '新しい版（0.3.0）があります');
  assert.equal(app.all(INSTALL).length, 1);
  assert.equal(app.text(CHECK), '更新して再起動');
  await app.click(CHECK);
  assert.equal(app.callsOf('install_update').length, 1);
  assert.match(app.text(STATUS), /更新しています/);
  assert.ok(app.is(CHECK, '[disabled]'));
  assert.ok(app.is(INSTALL, '[disabled]'));
});

test('a check by hand that fails says so and can be repeated', async () => {
  const app = await openApp();
  app.fake.replies['check_for_update'] = refusing('つながりません');
  await app.click(CHECK);
  assert.equal(app.text(STATUS), 'つながりません');
  assert.ok(app.is(STATUS, '.notice-error'));
  delete app.fake.replies['check_for_update'];
  await app.click(CHECK);
  assert.equal(app.text(STATUS), 'お使いの版が最新です');
});

test('a slow check cannot be started twice', async () => {
  const app = await openApp();
  const { promise } = Promise.withResolvers<null>();
  app.fake.replies['check_for_update'] = () => promise;
  await app.click(CHECK);
  assert.ok(app.is(CHECK, '[disabled]'));
  app.fake.heard.get(MENU_EVENT)?.({ payload: null });
  await app.pause();
  assert.equal(app.fake.commands.length, 2);
});

test('the help menu goes to the version and checks it', async () => {
  const app = await openApp();
  const chosen = app.fake.heard.get(MENU_EVENT);
  assert.ok(chosen);
  chosen({ payload: null });
  await app.pause();
  assert.equal(app.text(STATUS), 'お使いの版が最新です');
  assert.deepEqual(app.fake.scrolls, ['.version']);
});

test('the help menu does not install a version by itself', async () => {
  const app = await appWithUpdate();
  app.fake.heard.get(MENU_EVENT)?.({ payload: null });
  await app.pause();
  assert.equal(app.callsOf('install_update').length, 0);
  assert.equal(app.text(CHECK), '更新して再起動');
});
