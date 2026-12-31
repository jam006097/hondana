"use strict";
(() => {
  // bookmarklet/page.ts
  function asRecord(value) {
    return typeof value === "object" && value !== null ? value : null;
  }
  function asList(value) {
    const items = Array.isArray(value) ? value : [];
    return items.map((item) => asRecord(item) ?? {});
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
    return reached(() => window.fetch(path, init));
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

  // bookmarklet/kobo.ts
  var HOST = "books.rakuten.co.jp";
  var LIBRARY_PATH = "/e-book/kobo/library";
  var PAGE_SIZE = 100;
  var MAX_PAGES = 200;
  var RECENTLY_VIEWED = "2";
  var BOUGHT_AND_PREVIEWS = "0";
  var PREVIEW = "1";
  var SIGNED_OUT = "01";
  var UNREADABLE = "楽天Koboの返事を読めませんでした";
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
  function pickItem(item) {
    return {
      id: item["productId"],
      title: item["title"],
      authors: item["contributors"],
      coverUrl: item["imageUrl"],
      sample: String(item["previewFlg"]) === PREVIEW
    };
  }
  function isSignedOut(reply) {
    const result = asRecord(asRecord(reply)?.["result"]);
    return result?.["resultStatus"] === SIGNED_OUT;
  }
  function resultOf(reply) {
    const result = asRecord(asRecord(reply)?.["result"]);
    if (isSignedOut(reply)) {
      throw new LoginNeeded();
    }
    if (!result || !Array.isArray(result["items"])) {
      throw new Error(UNREADABLE);
    }
    return result;
  }
  function isLastPage(result) {
    const meta = asRecord(result["meta"]);
    return !meta || Number(meta["endNum"]) >= Number(meta["sumCount"]);
  }
  async function collectKobo(page) {
    const items = [];
    for (let pageNumber = 1; pageNumber <= MAX_PAGES; pageNumber += 1) {
      const result = resultOf(await page.fetchJson(listPath(pageNumber)));
      const books = asList(result["items"]);
      items.push(...books.map(pickItem));
      if (books.length === 0 || isLastPage(result)) {
        break;
      }
    }
    const list = { format: "hondana-import", version: 1 };
    return { ...list, store: "kobo", order: "recent", items };
  }
  var koboSpec = {
    isLibraryPage: (page) => page.hostname === HOST && page.pathname.startsWith(LIBRARY_PATH),
    collect: collectKobo
  };

  // bookmarklet/desktop.ts
  var WRONG_PAGE = "ログインしたあと、本棚のページを開いてから読み込んでください";
  function resultOf2(collected, emptyMessage) {
    if ("loginNeeded" in collected) {
      return { state: "login" };
    }
    if (collected.items.length === 0 && emptyMessage) {
      return { state: "failed", message: emptyMessage };
    }
    return { state: "done", payload: JSON.stringify(collected) };
  }
  async function collect(page, spec) {
    if (!spec.isLibraryPage(page)) {
      return { state: "failed", message: WRONG_PAGE };
    }
    try {
      return resultOf2(await spec.collect(page), spec.emptyPageMessage);
    } catch (error) {
      if (error instanceof LoginNeeded) {
        return { state: "login" };
      }
      const reason = errorText(error);
      return { state: "failed", message: `取り込めませんでした: ${reason}` };
    }
  }
  async function collectForDesktop(slot, page, spec) {
    slot.__hondanaDesktopResult = { state: "running" };
    slot.__hondanaDesktopResult = await collect(page, spec);
  }
  function desktopProbe(slot) {
    return JSON.stringify(slot.__hondanaDesktopResult ?? null);
  }
  function installProbe(slot) {
    slot.__hondanaDesktopProbe = () => desktopProbe(slot);
  }

  // bookmarklet/entry/run.ts
  function runCollector(spec) {
    installProbe(window);
    void collectForDesktop(window, browserPage(), spec);
  }

  // bookmarklet/entry/collect-kobo.ts
  runCollector(koboSpec);
})();
