if (typeof module !== 'undefined') {
  globalThis.hondanaRunWith = require('./common.js').hondanaRunWith;
}

const HONDANA_HONTO_HOST = 'honto.jp';
const HONDANA_HONTO_MAX_ROWS = 2000;
const HONDANA_HONTO_PRODUCT = /\/pd_(\d+)\.html/;
const HONDANA_HONTO_EMPTY = 'このページに本が見つかりませんでした。hontoの「My本棚」を一覧表示にしてから、もう一度押してください';

function hondanaHontoText(element) {
  return element ? element.textContent.replace(/\s+/g, ' ').trim() : '';
}

function hondanaHontoRow(title) {
  let row = title;
  while (row.parentElement && !row.parentElement.querySelector('img') && row.parentElement !== row.ownerDocument.body) {
    row = row.parentElement;
  }
  return row.parentElement || row;
}

function hondanaHontoProductId(title, row) {
  const links = [title.closest('a'), ...row.querySelectorAll('a[href]')].filter(Boolean);
  for (const link of links) {
    const found = HONDANA_HONTO_PRODUCT.exec(link.getAttribute('href') || '');
    if (found) {
      return found[1];
    }
  }
  return null;
}

function hondanaPickHontoRow(document, index) {
  const title = document.getElementById('dy_030_prdNm[' + index + ']');
  if (!title) {
    return null;
  }
  const row = hondanaHontoRow(title);
  const image = row.querySelector('img[src^="https://"]');
  return {
    id: hondanaHontoProductId(title, row),
    title: hondanaHontoText(title),
    authors: hondanaHontoText(document.getElementById('dy_030_athrNm[' + index + ']')),
    coverUrl: image ? image.getAttribute('src') : null,
  };
}

async function hondanaCollectHonto(env) {
  const items = [];
  for (let index = 0; index < HONDANA_HONTO_MAX_ROWS; index += 1) {
    const item = hondanaPickHontoRow(env.document, index);
    if (!item) {
      break;
    }
    if (item.id && item.title) {
      items.push(item);
    }
  }
  return { format: 'hondana-import', version: 1, store: 'honto', items };
}

const HONDANA_HONTO_SPEC = {
  isLibraryPage: (env) => env.hostname === HONDANA_HONTO_HOST,
  wrongPageMessage: 'hontoの本棚ページ（https://honto.jp）で押してください',
  collect: hondanaCollectHonto,
  emptyPageMessage: HONDANA_HONTO_EMPTY,
  onEmpty: (env) => {
    env.alert(HONDANA_HONTO_EMPTY);
    return 'empty';
  },
};

function hondanaRunHonto(appOrigin, env) {
  return hondanaRunWith(appOrigin, env, HONDANA_HONTO_SPEC);
}

if (typeof module !== 'undefined') {
  module.exports = { hondanaRunHonto, hondanaCollectHonto, HONDANA_HONTO_SPEC };
}
