import assert from 'node:assert/strict';
import test from 'node:test';
import { ONE_KINDLE_BOOK } from './books.ts';
import { openApp } from './harness.ts';

const helpFor = (topic: string) => `.help-button[data-help="${topic}"]`;

test('the controls are named for screen readers', async () => {
  const app = await openApp();
  await app.collect('kindle', ONE_KINDLE_BOOK);
  const names = {
    'input[type=search]': '書名・著者で探す',
    'select.sort': '並べ替え',
    '.segmented': 'ストアで絞り込む',
    'select.grouping': 'まとめ方',
  };
  for (const [selector, name] of Object.entries(names)) {
    assert.equal(app.attribute(selector, 'aria-label'), name);
  }
});

test('question marks open one short answer at a time', async () => {
  const app = await openApp();
  await app.collect('kindle', ONE_KINDLE_BOOK);
  const names = app.attributes('.help-button', 'aria-label');
  assert.ok(names.length >= 6);
  assert.ok(names.every((name) => /^「.+」の説明$/.test(name ?? '')));
  assert.equal(app.all('.help-bubble').length, 0);
  await app.click(helpFor('grouping'));
  assert.equal(app.all('.help-bubble').length, 1);
  assert.match(app.text('.help-bubble'), /シリーズ/);
  assert.ok(app.is(helpFor('grouping'), '[aria-expanded="true"]'));
  await app.click(helpFor('saving'));
  assert.equal(app.all('.help-bubble').length, 1);
  assert.match(app.text('.help-bubble'), /このパソコン/);
  await app.click('.help-close');
  assert.equal(app.all('.help-bubble').length, 0);
});

test('an answer closes with the Escape key', async () => {
  const app = await openApp();
  await app.click(helpFor('import'));
  assert.equal(app.all('.help-bubble').length, 1);
  const { window } = app.fake;
  const escape = new window.KeyboardEvent('keydown', { key: 'Escape' });
  window.dispatchEvent(escape);
  await app.settle();
  assert.equal(app.all('.help-bubble').length, 0);
});

test('question marks that sit apart say what they are about', async () => {
  const app = await openApp();
  assert.equal(app.text(helpFor('privacy')), '安心して使えるしくみ?');
  assert.equal(app.text(helpFor('login')), 'ログインについて?');
  assert.equal(app.text(helpFor('import')), '?');
  const plain = '.card.import .card-head .help-button:not(.labeled)';
  assert.equal(app.all(plain).length, 1);
});

test('the tagline names all three stores', async () => {
  const app = await openApp();
  const lead = 'Kindle・楽天Kobo・hontoの本を、ひとつの本棚に。';
  assert.equal(app.text('.site-header .lead'), lead);
  assert.doesNotMatch(app.text('body'), /準備中/);
});

test('the refresh button explains itself', async () => {
  const app = await openApp();
  await app.collect('kindle', ONE_KINDLE_BOOK);
  await app.click(helpFor('refresh'));
  assert.match(app.text('.help-bubble'), /新しく買った本/);
  assert.match(app.text('.help-bubble'), /勝手に/);
});

test('the first steps are there only until books are', async () => {
  const app = await openApp();
  assert.equal(app.all('.first-steps li').length, 3);
  assert.match(app.text('.empty'), /^まだ本がありません/);
  await app.collect('kindle', ONE_KINDLE_BOOK);
  assert.equal(app.all('.first-steps').length, 0);
  assert.equal(app.all('.empty').length, 0);
  assert.equal(app.all('.login-is-yours').length, 0);
});

test('the footer links to the open source licenses', async () => {
  const app = await openApp();
  assert.equal(app.attribute('a.licenses', 'href'), 'licenses.html');
});

test('explains that the login is never read', async () => {
  const app = await openApp();
  assert.match(
    app.text('body'),
    /ログイン状態は普通のブラウザと同じく、このパソコンの中だけに残ります/,
  );
  assert.match(
    app.text('body'),
    /入力した内容を、このアプリが見たり保存したりすることはありません/,
  );
});
