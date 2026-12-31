const HONDANA_KOBO_HOST = 'books.rakuten.co.jp';
const HONDANA_KOBO_LIBRARY_PATH = '/e-book/kobo/library';
const HONDANA_KOBO_PAGE_SIZE = 100;
const HONDANA_KOBO_MAX_PAGES = 200;
const HONDANA_KOBO_RECENTLY_VIEWED = '2';
const HONDANA_KOBO_BOUGHT_AND_PREVIEWS = '0';
const HONDANA_KOBO_PREVIEW = '1';

function hondanaKoboListPath(pageNumber) {
  const params = new URLSearchParams({
    kw: '',
    sort: HONDANA_KOBO_RECENTLY_VIEWED,
    pn: String(pageNumber),
    pc: String(HONDANA_KOBO_PAGE_SIZE),
    sync: '0',
    pv: HONDANA_KOBO_BOUGHT_AND_PREVIEWS,
  });
  return HONDANA_KOBO_LIBRARY_PATH + '/web-api?' + params.toString();
}

function hondanaPickKoboItem(item) {
  return {
    id: item.productId,
    title: item.title,
    authors: item.contributors,
    coverUrl: item.imageUrl,
    sample: String(item.previewFlg) === HONDANA_KOBO_PREVIEW,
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
  return { format: 'hondana-import', version: 1, store: 'kobo', order: 'recent', items };
}

const HONDANA_KOBO_SPEC = {
  isLibraryPage: (env) => env.hostname === HONDANA_KOBO_HOST && env.pathname.startsWith(HONDANA_KOBO_LIBRARY_PATH),
  collect: hondanaCollectKobo,
};

if (typeof module !== 'undefined') {
  module.exports = { hondanaCollectKobo, HONDANA_KOBO_SPEC };
}
