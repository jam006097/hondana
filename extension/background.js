const HONDANA_APP_ORIGIN = 'https://hondana-efk.pages.dev';
const HONDANA_REQUEST_LIFETIME_MS = 30 * 60 * 1000;
const HONDANA_STORES = new Map([
  ['kindle', { origin: 'https://read.amazon.co.jp', libraryPath: '/kindle-library' }],
  ['kobo', { origin: 'https://books.rakuten.co.jp', libraryPath: '/e-book/kobo/library/' }],
]);

function hondanaRequestKey(tabId) {
  return 'request:' + tabId;
}

async function hondanaStart(browser, message, sender) {
  const store = HONDANA_STORES.get(message.store);
  if (!store || sender.origin !== HONDANA_APP_ORIGIN) {
    return;
  }
  const storeTab = await browser.openTab();
  await browser.save(hondanaRequestKey(storeTab), {
    origin: store.origin,
    appTab: sender.tabId,
    startedAt: browser.now(),
  });
  await browser.goTo(storeTab, store.origin + store.libraryPath);
}

async function hondanaFindRequest(browser, sender) {
  const request = await browser.load(hondanaRequestKey(sender.tabId));
  const valid =
    request && request.origin === sender.origin && browser.now() - request.startedAt <= HONDANA_REQUEST_LIFETIME_MS;
  return valid ? request : null;
}

async function hondanaDeliver(browser, request, message, sender) {
  await browser.forget(hondanaRequestKey(sender.tabId));
  await browser.send(request.appTab, { type: 'deliver', origin: request.origin, text: message.text });
  await browser.show(request.appTab);
  await browser.close(sender.tabId);
}

async function hondanaHandleMessage(browser, message, sender) {
  if (message.type === 'start') {
    return hondanaStart(browser, message, sender);
  }
  const request = await hondanaFindRequest(browser, sender);
  if (message.type === 'ready') {
    return request !== null;
  }
  if (request && message.type === 'collected') {
    return hondanaDeliver(browser, request, message, sender);
  }
  if (request && message.type === 'failed') {
    return browser.send(request.appTab, { type: 'failed', reason: message.reason });
  }
  return undefined;
}

function hondanaChrome() {
  const memory = chrome.storage.session;
  return {
    now: () => Date.now(),
    load: async (key) => (await memory.get(key))[key],
    save: (key, value) => memory.set({ [key]: value }),
    forget: (key) => memory.remove(key),
    openTab: async () => (await chrome.tabs.create({ active: true })).id,
    goTo: (tab, url) => chrome.tabs.update(tab, { url }),
    show: (tab) => chrome.tabs.update(tab, { active: true }),
    close: (tab) => chrome.tabs.remove(tab),
    send: (tab, message) => chrome.tabs.sendMessage(tab, message),
  };
}

if (typeof module !== 'undefined') {
  module.exports = { hondanaHandleMessage };
} else {
  chrome.runtime.onMessage.addListener((message, sender, reply) => {
    hondanaHandleMessage(hondanaChrome(), message, { origin: sender.origin, tabId: sender.tab && sender.tab.id }).then(
      reply,
      () => reply(undefined),
    );
    return true;
  });
}
