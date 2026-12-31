if (typeof module !== 'undefined') {
  globalThis.hondanaErrorText = require('./common.js').hondanaErrorText;
}

const HONDANA_READER_RESULT = '__hondanaDesktopResult';
const HONDANA_KOBO_READER_LINK_PATH = '/e-book/kobo/library/web-api/webreaderAuthLink';
const HONDANA_KOBO_READER_DOMAIN = '.kobo.com';
const HONDANA_KOBO_REPLY_OK = '00';
const HONDANA_KOBO_NOT_READABLE =
  'この本はブラウザでは開けませんでした。小説などの文字の本は、楽天Koboのアプリで読んでください。漫画や雑誌なのに開かない時は「楽天Koboにログイン」でログインし直してください';

function hondanaIsKoboReader(link) {
  try {
    const url = new URL(link);
    return url.protocol === 'https:' && url.hostname.endsWith(HONDANA_KOBO_READER_DOMAIN);
  } catch {
    return false;
  }
}

async function hondanaOpenKoboBook(page, env, productId) {
  page[HONDANA_READER_RESULT] = { state: 'running' };
  try {
    const reply = await env.postJson(HONDANA_KOBO_READER_LINK_PATH, { productId });
    const result = (reply && reply.result) || {};
    if (result.resultCode === HONDANA_KOBO_REPLY_OK && hondanaIsKoboReader(result.url)) {
      env.go(result.url);
      return 'opened';
    }
    page[HONDANA_READER_RESULT] = { state: 'failed', message: HONDANA_KOBO_NOT_READABLE };
  } catch (error) {
    page[HONDANA_READER_RESULT] = { state: 'failed', message: '本を開けませんでした: ' + hondanaErrorText(error) };
  }
  return 'failed';
}

function hondanaKoboReaderEnv() {
  return {
    postJson: (path, body) =>
      window
        .fetch(path, {
          method: 'POST',
          headers: { 'Content-Type': 'application/json; charset=utf-8' },
          body: JSON.stringify(body),
        })
        .then((response) => response.json()),
    go: (url) => window.location.assign(url),
  };
}

if (typeof module !== 'undefined') {
  module.exports = { hondanaOpenKoboBook };
}
