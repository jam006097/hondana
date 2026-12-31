import assert from 'node:assert/strict';
import test from 'node:test';
import type { Handler } from './fake-window.ts';
import { openApp, refusing } from './harness.ts';

const INSTALL = 'button.install-update';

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
