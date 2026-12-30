if (typeof module !== 'undefined') {
  globalThis.hondanaRunWith = require('./common.js').hondanaRunWith;
}

const HONDANA_KOBO_HOST = 'books.rakuten.co.jp';
const HONDANA_KOBO_LIBRARY_PATH = '/e-book/kobo/library';
const HONDANA_KOBO_PAGE_SIZE = 100;
const HONDANA_KOBO_MAX_PAGES = 200;
const HONDANA_KOBO_SORT_BY_PURCHASE = '4';

function hondanaKoboListPath(pageNumber) {
  const params = new URLSearchParams({
    kw: '',
    sort: HONDANA_KOBO_SORT_BY_PURCHASE,
    pn: String(pageNumber),
    pc: String(HONDANA_KOBO_PAGE_SIZE),
    sync: '0',
    pv: '1',
  });
  return HONDANA_KOBO_LIBRARY_PATH + '/web-api?' + params.toString();
}

function hondanaPickKoboItem(item) {
  return {
    id: item.productId,
    title: item.title,
    authors: item.contributors,
    url: 'https://' + HONDANA_KOBO_HOST + '/rk/' + item.productId + '/',
    coverUrl: item.imageUrl,
  };
}

async function hondanaCollectKobo(env) {
  const items = [];
  for (let pageNumber = 1; pageNumber <= HONDANA_KOBO_MAX_PAGES; pageNumber += 1) {
    const body = await env.fetchJson(hondanaKoboListPath(pageNumber));
    const result = body && body.result;
    const list = result && Array.isArray(result.items) ? result.items : [];
    list.forEach((item) => items.push(hondanaPickKoboItem(item)));
    const meta = result && result.meta;
    if (list.length === 0 || !meta || meta.endNum >= meta.sumCount) {
      break;
    }
  }
  return { format: 'hondana-import', version: 1, store: 'kobo', items };
}

function hondanaShape(value) {
  if (value === null) {
    return 'null';
  }
  if (Array.isArray(value)) {
    return value.length > 0 ? [hondanaShape(value[0])] : [];
  }
  if (typeof value === 'object') {
    return Object.fromEntries(Object.keys(value).map((key) => [key, hondanaShape(value[key])]));
  }
  return typeof value;
}

async function hondanaKoboDiagnose(env) {
  const reply = await env.fetchJson(hondanaKoboListPath(1));
  await env.copy(JSON.stringify({ kind: 'hondana-kobo-shape', shape: hondanaShape(reply) }));
  env.alert('本が見つかりませんでした。一覧データの形（書名などの中身は含みません）をコピーしたので、開発者に貼って送ってください');
  return 'diagnosed';
}

const HONDANA_KOBO_SPEC = {
  isLibraryPage: (env) => env.hostname === HONDANA_KOBO_HOST && env.pathname.startsWith(HONDANA_KOBO_LIBRARY_PATH),
  wrongPageMessage: '楽天Koboのライブラリページ（https://books.rakuten.co.jp/e-book/kobo/library/）で押してください',
  collect: hondanaCollectKobo,
  onEmpty: hondanaKoboDiagnose,
};

function hondanaRunKobo(appOrigin, env) {
  return hondanaRunWith(appOrigin, env, HONDANA_KOBO_SPEC);
}

if (typeof module !== 'undefined') {
  module.exports = { hondanaRunKobo, hondanaCollectKobo, hondanaShape, HONDANA_KOBO_SPEC };
}
