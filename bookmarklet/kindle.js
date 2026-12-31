if (typeof module !== 'undefined') {
  globalThis.hondanaRunWith = require('./common.js').hondanaRunWith;
}

const HONDANA_KINDLE_HOST = 'read.amazon.co.jp';
const HONDANA_KINDLE_PAGE_SIZE = 50;
const HONDANA_KINDLE_MAX_PAGES = 400;

function hondanaPickKindleItem(item) {
  return {
    asin: item.asin,
    title: item.title,
    authors: item.authors,
    productUrl: item.productUrl,
    readerUrl: item.webReaderUrl,
    percentageRead: item.percentageRead,
  };
}

async function hondanaCollectKindle(env) {
  const items = [];
  let token = null;
  for (let page = 0; page < HONDANA_KINDLE_MAX_PAGES; page += 1) {
    const params = new URLSearchParams({
      query: '',
      libraryType: 'BOOKS',
      sortType: 'recency',
      querySize: String(HONDANA_KINDLE_PAGE_SIZE),
    });
    if (token) {
      params.set('paginationToken', token);
    }
    const body = await env.fetchJson('/kindle-library/search?' + params.toString());
    const list = Array.isArray(body.itemsList) ? body.itemsList : [];
    list.forEach((item) => items.push(hondanaPickKindleItem(item)));
    token = body.paginationToken;
    if (!token) {
      break;
    }
  }
  return { format: 'hondana-import', version: 1, store: 'kindle', order: 'recent', items };
}

const HONDANA_KINDLE_SPEC = {
  isLibraryPage: (env) => env.hostname === HONDANA_KINDLE_HOST,
  wrongPageMessage: 'Kindleの本棚ページ（https://read.amazon.co.jp）で押してください',
  collect: hondanaCollectKindle,
};

function hondanaRunKindle(appOrigin, env) {
  return hondanaRunWith(appOrigin, env, HONDANA_KINDLE_SPEC);
}

if (typeof module !== 'undefined') {
  module.exports = { hondanaRunKindle, hondanaCollectKindle, HONDANA_KINDLE_SPEC };
}
