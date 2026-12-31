const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { JSDOM } = require('jsdom');

const program = fs.readFileSync(path.join(__dirname, 'reader-look.js'), 'utf8');

function look(html) {
  const { window } = new JSDOM(`<!DOCTYPE html><body>${html}</body>`, { url: 'https://viewer.example/book?id=1', runScripts: 'outside-only' });
  return JSON.parse(window.eval(program));
}

test('a blank page or a small icon is not a drawn page', () => {
  assert.equal(look('').drawn, 0);
  assert.equal(look('<canvas width="20" height="20"></canvas>').drawn, 0);
});

test('a large canvas is a drawn page', () => {
  assert.equal(look('<canvas width="800" height="1200"></canvas>').drawn, 1);
});

test('the look tells the place without the query', () => {
  const seen = look('');
  assert.equal(seen.origin + seen.path, 'https://viewer.example/book');
});
