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
  async function fetchOk(path) {
    const response = await window.fetch(path);
    if (!response.ok) {
      throw new Error(`HTTP ${String(response.status)}`);
    }
    return response;
  }
  async function fetchJson(path) {
    const response = await fetchOk(path);
    return response.json();
  }
  async function fetchPage(path) {
    const response = await fetchOk(path);
    const html = await response.text();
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
  function resultOf(reply) {
    const result = asRecord(asRecord(reply)?.["result"]);
    const items = result?.["items"];
    if (!result || items !== null && !Array.isArray(items)) {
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
