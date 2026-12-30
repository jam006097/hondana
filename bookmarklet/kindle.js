const HONDANA_KINDLE_HOST = 'read.amazon.co.jp';
const HONDANA_PAGE_SIZE = 50;
const HONDANA_MAX_PAGES = 400;
const HONDANA_POST_INTERVAL_MS = 500;
const HONDANA_POST_ATTEMPTS = 20;

function hondanaPickKindleItem(item) {
  return {
    asin: item.asin,
    title: item.title,
    authors: item.authors,
    productUrl: item.productUrl,
    percentageRead: item.percentageRead,
  };
}

async function hondanaCollectKindle(fetchJson) {
  const items = [];
  let token = null;
  for (let page = 0; page < HONDANA_MAX_PAGES; page += 1) {
    const params = new URLSearchParams({
      query: '',
      libraryType: 'BOOKS',
      sortType: 'acquisition_desc',
      querySize: String(HONDANA_PAGE_SIZE),
    });
    if (token) {
      params.set('paginationToken', token);
    }
    const body = await fetchJson('/kindle-library/search?' + params.toString());
    const list = Array.isArray(body.itemsList) ? body.itemsList : [];
    list.forEach((item) => items.push(hondanaPickKindleItem(item)));
    token = body.paginationToken;
    if (!token) {
      break;
    }
  }
  return { format: 'hondana-import', version: 1, store: 'kindle', items };
}

function hondanaPostRepeatedly(target, text, appOrigin, env) {
  let attempts = 0;
  const timer = env.setInterval(() => {
    target.postMessage(text, appOrigin);
    attempts += 1;
    if (attempts >= HONDANA_POST_ATTEMPTS) {
      env.clearInterval(timer);
    }
  }, HONDANA_POST_INTERVAL_MS);
}

async function hondanaRunKindle(appOrigin, env) {
  if (env.hostname !== HONDANA_KINDLE_HOST) {
    env.alert('Kindleの本棚ページ（https://read.amazon.co.jp）で押してください');
    return 'wrong-page';
  }
  const target = env.open(appOrigin + '/#import', 'hondana-import');
  try {
    const payload = await hondanaCollectKindle(env.fetchJson);
    const text = JSON.stringify(payload);
    const count = payload.items.length;
    if (target) {
      hondanaPostRepeatedly(target, text, appOrigin, env);
      env.alert(count + '冊の一覧をアプリのタブに渡しました');
      return 'sent';
    }
    await env.copy(text);
    env.alert(count + '冊の一覧をコピーしました。アプリの「貼り付けて取り込む」に貼ってください');
    return 'copied';
  } catch (error) {
    env.alert('取り込めませんでした: ' + (error && error.message ? error.message : String(error)));
    return 'failed';
  }
}

function hondanaBrowserEnv() {
  return {
    hostname: window.location.hostname,
    fetchJson: (path) =>
      window.fetch(path).then((response) => {
        if (!response.ok) {
          throw new Error('HTTP ' + response.status);
        }
        return response.json();
      }),
    open: (url, name) => window.open(url, name),
    copy: (text) => window.navigator.clipboard.writeText(text),
    alert: (message) => window.alert(message),
    setInterval: (fn, ms) => window.setInterval(fn, ms),
    clearInterval: (id) => window.clearInterval(id),
  };
}

if (typeof module !== 'undefined') {
  module.exports = { hondanaRunKindle, hondanaCollectKindle };
}
