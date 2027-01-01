"use strict";
(() => {
  // store-scripts/shared/page.ts
  function asRecord(value) {
    return typeof value === "object" && value !== null ? value : null;
  }
  function errorText(error) {
    return error instanceof Error ? error.message : String(error);
  }
  var LoginNeeded = class extends Error {
  };
  var SENT_AWAY = "opaqueredirect";
  var OUT_OF_REACH = "ストアにつながりませんでした。ネットにつながっているか確かめて、もう一度押してください";
  async function reached(work) {
    try {
      return await work();
    } catch {
      throw new Error(OUT_OF_REACH);
    }
  }
  function ask(path, init) {
    return reached(() => window.fetch(path, { ...init, cache: "no-store" }));
  }
  function textOf(response) {
    return reached(() => response.text());
  }
  async function jsonOf(response) {
    const text = await textOf(response);
    try {
      return JSON.parse(text);
    } catch {
      return null;
    }
  }
  async function askWithoutLeaving(path, init) {
    const response = await ask(path, { ...init, redirect: "manual" });
    if (response.type === SENT_AWAY) {
      throw new LoginNeeded();
    }
    return response;
  }
  function ensureOk(response) {
    if (!response.ok) {
      throw new Error(`HTTP ${String(response.status)}`);
    }
    return response;
  }
  async function fetchJson(path) {
    return jsonOf(ensureOk(await askWithoutLeaving(path)));
  }
  async function fetchPage(path) {
    const response = ensureOk(await ask(path));
    const html = await textOf(response);
    return {
      path: new URL(response.url, window.location.href).pathname,
      document: new window.DOMParser().parseFromString(html, "text/html")
    };
  }
  function browserPage() {
    return {
      hostname: window.location.hostname,
      pathname: window.location.pathname,
      document: window.document,
      fetchJson,
      fetchPage
    };
  }

  // store-scripts/stores/kobo/shelf.ts
  var LIBRARY_PATH = "/e-book/kobo/library";
  var PAGE_SIZE = 100;
  var RECENTLY_VIEWED = "2";
  var BOUGHT_AND_PREVIEWS = "0";
  var SIGNED_OUT = "01";
  function listPath(pageNumber) {
    const params = new URLSearchParams({
      kw: "",
      sort: RECENTLY_VIEWED,
      pn: String(pageNumber),
      pc: String(PAGE_SIZE),
      sync: "0",
      pv: BOUGHT_AND_PREVIEWS
    });
    return `${LIBRARY_PATH}/web-api?${params.toString()}`;
  }
  function isSignedOut(reply) {
    const result = asRecord(asRecord(reply)?.["result"]);
    return result?.["resultStatus"] === SIGNED_OUT;
  }

  // store-scripts/shared/open-book.ts
  function resultOf(finding) {
    return "login" in finding ? { state: "login" } : { state: "failed", message: finding.reason };
  }
  function failureOf(error) {
    if (error instanceof LoginNeeded) {
      return { state: "login" };
    }
    const message = `本を開けませんでした: ${errorText(error)}`;
    return { state: "failed", message };
  }
  async function openBook(slot, find, go) {
    slot.__hondanaDesktopResult = { state: "running" };
    try {
      const finding = await find();
      if ("link" in finding) {
        go(finding.link);
      } else {
        slot.__hondanaDesktopResult = resultOf(finding);
      }
    } catch (error) {
      slot.__hondanaDesktopResult = failureOf(error);
    }
  }
  function placeOf(link) {
    try {
      return new URL(link);
    } catch {
      return null;
    }
  }
  function officialLink(link, domain) {
    const place = typeof link === "string" ? placeOf(link) : null;
    const official = place?.protocol === "https:" && place.hostname.endsWith(domain);
    return official ? String(link) : null;
  }
  function goTo(link) {
    window.location.assign(link);
  }

  // store-scripts/stores/kobo/reader.ts
  var LINK_PATH = "/e-book/kobo/library/web-api/webreaderAuthLink";
  var READER_DOMAIN = ".kobo.com";
  var REPLY_OK = "00";
  var NOT_READABLE = "この本はブラウザでは開けませんでした。小説などの文字の本は、楽天Koboのアプリで読んでください。漫画や雑誌なのに開かない時は「楽天Koboにログイン」でログインし直してください";
  async function findKoboReader(page, productId) {
    const reply = asRecord(await page.postJson(LINK_PATH, { productId }));
    if (isSignedOut(reply) && isSignedOut(await page.fetchJson(listPath(1)))) {
      return { login: true };
    }
    const result = asRecord(reply?.["result"]);
    const link = result?.["resultCode"] === REPLY_OK ? officialLink(result["url"], READER_DOMAIN) : null;
    return link ? { link } : { reason: NOT_READABLE };
  }
  function koboReaderPage() {
    return {
      ...browserPage(),
      postJson: async (path, body) => {
        const response = await askWithoutLeaving(path, {
          method: "POST",
          headers: { "Content-Type": "application/json; charset=utf-8" },
          body: JSON.stringify(body)
        });
        return jsonOf(response);
      }
    };
  }

  // store-scripts/shared/desktop.ts
  function desktopProbe(slot) {
    return JSON.stringify(slot.__hondanaDesktopResult ?? null);
  }
  function installProbe(slot) {
    slot.__hondanaDesktopProbe = () => desktopProbe(slot);
  }

  // store-scripts/entry/run.ts
  function runReader(find) {
    installProbe(window);
    void openBook(window, find, goTo);
  }

  // store-scripts/entry/read-kobo.ts
  runReader(() => findKoboReader(koboReaderPage(), HONDANA_BOOK_ID));
})();
