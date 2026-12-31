const HONDANA_HONTO_HOST = 'honto.jp';
const HONDANA_HONTO_LOGIN_PATH = '/reg/login';
const HONDANA_HONTO_LIST_SIZE = 50;
const HONDANA_HONTO_MAX_PAGES = 200;
const HONDANA_HONTO_PRODUCT = /\/pd_(\d+)\.html/;
const HONDANA_HONTO_SERIES = /\/pd-series_([\w-]+)\.html/;
const HONDANA_HONTO_COVER_ID = /\/(\d+)_\d+\.\w+$/;
const HONDANA_HONTO_COUNT = /([\d,]+)\s*件中\s*[\d,]+\s*件\s*[～〜~-]\s*([\d,]+)\s*件/;
const HONDANA_HONTO_NOT_OWNED = '未購入';
const HONDANA_HONTO_EMPTY =
  'hontoの本棚に電子書籍が見つかりませんでした。hontoにログインしているか確かめて、もう一度押してください';

function hondanaHontoText(element) {
  return element ? element.textContent.replace(/\s+/g, ' ').trim() : '';
}

function hondanaHontoImage(area) {
  const image = area ? area.querySelector('img[src^="https://"]') : null;
  return image ? image.getAttribute('src') : null;
}

function hondanaHontoCount(document) {
  const found = HONDANA_HONTO_COUNT.exec(hondanaHontoText(document.body));
  return found ? { total: hondanaHontoNumber(found[1]), last: hondanaHontoNumber(found[2]) } : null;
}

function hondanaHontoNumber(text) {
  return Number(text.replaceAll(',', ''));
}

async function hondanaHontoPages(env, pathOf) {
  const pages = [];
  for (let pageNumber = 1; pageNumber <= HONDANA_HONTO_MAX_PAGES; pageNumber += 1) {
    const { path, document } = await env.fetchPage(pathOf(pageNumber));
    if (path.startsWith(HONDANA_HONTO_LOGIN_PATH)) {
      return { pages, complete: false, loginNeeded: true };
    }
    const count = hondanaHontoCount(document);
    if (!count) {
      return { pages, complete: false };
    }
    pages.push(document);
    if (count.last >= count.total) {
      return { pages, complete: true };
    }
  }
  return { pages, complete: false };
}

function hondanaHontoRows(document) {
  return [...document.querySelectorAll('[id^="dy_030_prdNm["]')].map((title) => {
    const place = title.id.slice(title.id.indexOf('['));
    return {
      href: title.getAttribute('href') || '',
      title: hondanaHontoText(title),
      authors: [...document.querySelectorAll('[id="dy_030_athrNm' + place + '"]')].map(hondanaHontoText),
      coverUrl: hondanaHontoImage(document.getElementById('dy_030_prdImgFlId' + place)),
    };
  });
}

function hondanaHontoVolume(tile, authors) {
  const cover = hondanaHontoImage(tile);
  const id = HONDANA_HONTO_COVER_ID.exec(cover || '');
  return {
    id: id ? id[1] : null,
    title: hondanaHontoText(tile.querySelector('.my-shelf-series-box__title')),
    authors,
    coverUrl: cover ? cover.replace('/45/60/', '/180/250/') : null,
  };
}

function hondanaHontoOwned(tile) {
  return hondanaHontoText(tile.querySelector('.my-shelf-status-icon')) !== HONDANA_HONTO_NOT_OWNED;
}

async function hondanaHontoVolumes(env, seriesId, row) {
  const { pages, complete } = await hondanaHontoPages(
    env,
    (pageNumber) => '/my/shelf/series.html?' + new URLSearchParams({ srsid: seriesId, srt: '0', pgno: String(pageNumber) }),
  );
  if (!complete) {
    throw new Error('「' + row.title + '」の巻を読めませんでした。もう一度押してください');
  }
  const owned = pages
    .flatMap((document) => [...document.querySelectorAll('[id^="myShelfModalTooltip"]')])
    .filter(hondanaHontoOwned);
  return owned.length > 0
    ? owned.map((tile) => hondanaHontoVolume(tile, row.authors))
    : [hondanaHontoBook(row)];
}

function hondanaHontoBook(row) {
  const product = HONDANA_HONTO_PRODUCT.exec(row.href);
  return { id: product ? product[1] : null, title: row.title, authors: row.authors, coverUrl: row.coverUrl };
}

async function hondanaCollectHonto(env) {
  const { pages, complete, loginNeeded } = await hondanaHontoPages(
    env,
    (pageNumber) =>
      '/my/shelf.html?' +
      new URLSearchParams({ icl: '2', dsptp: '2', dspno: String(HONDANA_HONTO_LIST_SIZE), pgno: String(pageNumber) }),
  );
  if (loginNeeded) {
    return { loginNeeded };
  }
  if (!complete && pages.length > 0) {
    throw new Error('hontoの本棚を途中までしか読めませんでした。もう一度押してください');
  }
  const items = [];
  for (const row of pages.flatMap(hondanaHontoRows)) {
    const series = HONDANA_HONTO_SERIES.exec(row.href);
    items.push(...(series ? await hondanaHontoVolumes(env, series[1], row) : [hondanaHontoBook(row)]));
  }
  return { format: 'hondana-import', version: 1, store: 'honto', items };
}

const HONDANA_HONTO_SPEC = {
  isLibraryPage: (env) => env.hostname === HONDANA_HONTO_HOST,
  collect: hondanaCollectHonto,
  emptyPageMessage: HONDANA_HONTO_EMPTY,
};

if (typeof module !== 'undefined') {
  module.exports = { hondanaCollectHonto, HONDANA_HONTO_SPEC };
}
