const fs = require('node:fs');
const path = require('node:path');
const { JSDOM } = require('jsdom');

const bundle = process.env.HONDANA_BUNDLE;
const glue = fs.readFileSync(path.join(bundle, 'hondana-web.js'), 'utf8');
const wasmBytes = fs.readFileSync(path.join(bundle, 'hondana-web_bg.wasm'));
const APP_ORIGIN = 'https://hondana.example';

async function settle(window) {
  for (let i = 0; i < 5; i += 1) {
    await new Promise((resolve) => window.setTimeout(resolve, 0));
  }
}

async function pause(window) {
  await new Promise((resolve) => window.setTimeout(resolve, 20));
  await settle(window);
}

async function openApp(options = {}) {
  const dom = new JSDOM('<!DOCTYPE html><html lang="ja"><head></head><body></body></html>', {
    url: APP_ORIGIN + (options.hash || '/'),
    runScripts: 'outside-only',
    pretendToBeVisual: true,
  });
  const { window } = dom;
  const timers = [];
  const realTimeout = window.setTimeout.bind(window);
  window.setTimeout = (fn, ms, ...rest) => {
    if ((ms || 0) >= 1000) {
      timers.push({ fn, ms });
      return 0;
    }
    return realTimeout(fn, ms, ...rest);
  };
  window.setInterval = (fn, ms) => {
    timers.push({ fn, ms, every: true });
    return 0;
  };
  const scrolls = [];
  window.scrollTo = (x, y) => scrolls.push(y);
  window.Element.prototype.scrollIntoView = function scrollIntoView() {
    scrolls.push('.' + this.classList[this.classList.length - 1]);
  };
  Object.defineProperty(window, 'scrollY', { value: 0, writable: true });
  const invokes = [];
  const replies = {};
  window.__TAURI__ = options.tauri
    ? options.tauri(window)
    : {
      core: {
        invoke: async (command, args) => {
          invokes.push({ command, args });
          return replies[command] ?? null;
        },
      },
    };
  if (options.storage) {
    Object.entries(options.storage).forEach(([key, value]) => window.localStorage.setItem(key, value));
  }
  window.eval(`${glue}\nwindow.hondanaInit = wasm_bindgen;`);
  const bytes = new window.Uint8Array(wasmBytes.length);
  bytes.set(wasmBytes);
  const init = new window.Object();
  init.module_or_path = bytes.buffer;
  await window.hondanaInit(init);
  await settle(window);
  const doc = window.document;
  const app = {
    window,
    doc,
    scrolls,
    timers,
    text: (selector) => (doc.querySelector(selector) || { textContent: '' }).textContent.trim(),
    all: (selector) => [...doc.querySelectorAll(selector)],
    invokes,
    async collect(store, data) {
      replies.collect_from_store = data;
      doc.querySelector(`button.store-collect[data-store="${store}"]`).click();
      await pause(window);
    },
    async input(selector, value) {
      const el = doc.querySelector(selector);
      el.value = value;
      el.dispatchEvent(new window.Event('input', { bubbles: true }));
      await settle(window);
    },
    async choose(selector, value) {
      const el = doc.querySelector(selector);
      el.value = value;
      el.dispatchEvent(new window.Event('change', { bubbles: true }));
      await settle(window);
    },
    async click(selector) {
      doc.querySelector(selector).click();
      await settle(window);
    },
    async check(selector, on) {
      const el = doc.querySelector(selector);
      el.checked = on;
      el.dispatchEvent(new window.Event('change', { bubbles: true }));
      await settle(window);
    },
    async chooseFile(selector, name, text) {
      const el = doc.querySelector(selector);
      const file = new window.File([text], name, { type: 'application/json' });
      Object.defineProperty(el, 'files', { value: [file], configurable: true });
      el.dispatchEvent(new window.Event('change', { bubbles: true }));
      await pause(window);
    },
    pause: () => pause(window),
    titles: () => [...doc.querySelectorAll('.book .title')].filter((el) => !el.closest('[hidden]') && !el.closest('.recent-row')).map((el) => el.textContent.trim()),
  };
  return app;
}

function kindlePayload(items) {
  return JSON.stringify({ format: 'hondana-import', version: 1, store: 'kindle', items });
}

function koboPayload(items) {
  return JSON.stringify({ format: 'hondana-import', version: 1, store: 'kobo', items });
}

module.exports = { openApp, kindlePayload, koboPayload, APP_ORIGIN };
