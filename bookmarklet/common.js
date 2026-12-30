const HONDANA_POST_INTERVAL_MS = 500;
const HONDANA_POST_ATTEMPTS = 20;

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

function hondanaErrorText(error) {
  return error && error.message ? error.message : String(error);
}

async function hondanaRunWith(appOrigin, env, spec) {
  if (!spec.isLibraryPage(env)) {
    env.alert(spec.wrongPageMessage);
    return 'wrong-page';
  }
  const target = env.open(appOrigin + '/#import', 'hondana-import');
  try {
    const payload = await spec.collect(env);
    const count = payload.items.length;
    if (count === 0 && spec.onEmpty) {
      if (target && typeof target.close === 'function') {
        target.close();
      }
      return spec.onEmpty(env);
    }
    const text = JSON.stringify(payload);
    if (target) {
      hondanaPostRepeatedly(target, text, appOrigin, env);
      env.alert(count + '冊の一覧をアプリのタブに渡しました');
      return 'sent';
    }
    await env.copy(text);
    env.alert(count + '冊の一覧をコピーしました。アプリの「貼り付けて取り込む」に貼ってください');
    return 'copied';
  } catch (error) {
    env.alert('取り込めませんでした: ' + hondanaErrorText(error));
    return 'failed';
  }
}

function hondanaBrowserEnv() {
  return {
    hostname: window.location.hostname,
    pathname: window.location.pathname,
    document: window.document,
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
  module.exports = { hondanaRunWith, hondanaBrowserEnv, hondanaErrorText };
}
