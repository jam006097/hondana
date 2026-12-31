if (typeof module !== 'undefined') {
  globalThis.hondanaErrorText = require('./common.js').hondanaErrorText;
}

const HONDANA_HONTO_READER_RESULT = '__hondanaDesktopResult';
const HONDANA_HONTO_SHELF_PATH = '/my/shelf.html';
const HONDANA_HONTO_READER_REQUEST = '/view_interface.php';
const HONDANA_HONTO_READER_LOGIN = '/reg/login';
const HONDANA_HONTO_READER_DOMAIN = '.web-viewer.honto.jp';
const HONDANA_HONTO_SHELF_BLOCK =
  /blockData\[['"]?\w+['"]?\]\s*=\s*\{\s*['"]?blockId['"]?\s*:\s*['"]?(\w+)['"]?\s*,\s*['"]?className['"]?\s*:\s*['"]([\w.]*MemDisplayMyBookShelf\w*)['"]/;
const HONDANA_HONTO_NOT_READABLE =
  'この本はブラウザでは開けませんでした。hontoの「ブラウザで読む」に対応していない本は、hontoのアプリで読んでください';

function hondanaIsHontoReader(link) {
  try {
    const url = new URL(link);
    return url.protocol === 'https:' && url.hostname.endsWith(HONDANA_HONTO_READER_DOMAIN);
  } catch {
    return false;
  }
}

function hondanaHontoShelfBlock(document) {
  const scripts = [...document.querySelectorAll('script:not([src])')].map((script) => script.textContent);
  const found = HONDANA_HONTO_SHELF_BLOCK.exec(scripts.join('\n'));
  return found ? { blockId: found[1], className: found[2] } : null;
}

async function hondanaAskHontoReader(env, block, productId) {
  if (!block) {
    return null;
  }
  const reply = await env.postForm(HONDANA_HONTO_READER_REQUEST, {
    browserViewer: '1',
    prdId: productId,
    isPart: 'true',
    noResponse: 'false',
    ...block,
  });
  try {
    const link = JSON.parse(reply).url;
    return hondanaIsHontoReader(link) ? link : null;
  } catch {
    return null;
  }
}

async function hondanaFindHontoReader(env, productId) {
  const link = await hondanaAskHontoReader(env, hondanaHontoShelfBlock(env.document), productId);
  if (link) {
    return { link };
  }
  const shelf = await env.fetchPage(HONDANA_HONTO_SHELF_PATH);
  if (shelf.path.startsWith(HONDANA_HONTO_READER_LOGIN)) {
    return { login: true };
  }
  return { link: await hondanaAskHontoReader(env, hondanaHontoShelfBlock(shelf.document), productId) };
}

async function hondanaOpenHontoBook(page, env, productId) {
  page[HONDANA_HONTO_READER_RESULT] = { state: 'running' };
  try {
    const { link, login } = await hondanaFindHontoReader(env, productId);
    if (login) {
      page[HONDANA_HONTO_READER_RESULT] = { state: 'login' };
      return 'login';
    }
    if (link) {
      env.go(link);
      return 'opened';
    }
    page[HONDANA_HONTO_READER_RESULT] = { state: 'failed', message: HONDANA_HONTO_NOT_READABLE };
  } catch (error) {
    page[HONDANA_HONTO_READER_RESULT] = { state: 'failed', message: '本を開けませんでした: ' + hondanaErrorText(error) };
  }
  return 'failed';
}

function hondanaHontoReaderEnv() {
  return {
    ...hondanaBrowserEnv(),
    postForm: (path, fields) =>
      window
        .fetch(path, {
          method: 'POST',
          headers: { 'Content-Type': 'application/x-www-form-urlencoded; charset=UTF-8' },
          body: new URLSearchParams(fields).toString(),
        })
        .then((response) => response.text()),
    go: (url) => window.location.assign(url),
  };
}

if (typeof module !== 'undefined') {
  module.exports = { hondanaOpenHontoBook };
}
