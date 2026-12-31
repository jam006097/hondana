if (typeof module !== 'undefined') {
  globalThis.hondanaErrorText = require('./common.js').hondanaErrorText;
}

const HONDANA_DESKTOP_RESULT = '__hondanaDesktopResult';
const HONDANA_DESKTOP_WRONG_PAGE = 'ログインしたあと、本棚のページを開いてから読み込んでください';

async function hondanaCollectForDesktop(page, env, spec) {
  page[HONDANA_DESKTOP_RESULT] = { state: 'running' };
  if (!spec.isLibraryPage(env)) {
    page[HONDANA_DESKTOP_RESULT] = { state: 'failed', message: HONDANA_DESKTOP_WRONG_PAGE };
    return 'wrong-page';
  }
  try {
    const payload = await spec.collect(env);
    if (payload.loginNeeded) {
      page[HONDANA_DESKTOP_RESULT] = { state: 'login' };
      return 'login';
    }
    if (payload.items.length === 0 && spec.emptyPageMessage) {
      page[HONDANA_DESKTOP_RESULT] = { state: 'failed', message: spec.emptyPageMessage };
      return 'failed';
    }
    page[HONDANA_DESKTOP_RESULT] = { state: 'done', payload: JSON.stringify(payload) };
    return 'done';
  } catch (error) {
    page[HONDANA_DESKTOP_RESULT] = { state: 'failed', message: '取り込めませんでした: ' + hondanaErrorText(error) };
    return 'failed';
  }
}

function hondanaDesktopProbe(page) {
  return JSON.stringify(page[HONDANA_DESKTOP_RESULT] || null);
}

if (typeof module !== 'undefined') {
  module.exports = { hondanaCollectForDesktop, hondanaDesktopProbe };
}
