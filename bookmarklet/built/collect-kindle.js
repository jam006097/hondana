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

  // bookmarklet/kindle.ts
  var HOST = "read.amazon.co.jp";
  var PAGE_SIZE = 50;
  var MAX_PAGES = 400;
  var SAMPLE = /sample/i;
  var UNREADABLE = "Kindleの返事を読めませんでした";
  function pickItem(item) {
    return {
      asin: item["asin"],
      title: item["title"],
      authors: item["authors"],
      productUrl: item["productUrl"],
      readerUrl: item["webReaderUrl"],
      percentageRead: item["percentageRead"],
      sample: [item["resourceType"], item["originType"]].some(
        (kind) => typeof kind === "string" && SAMPLE.test(kind)
      )
    };
  }
  function listPath(token) {
    const params = new URLSearchParams({
      query: "",
      libraryType: "BOOKS",
      sortType: "recency",
      querySize: String(PAGE_SIZE)
    });
    if (token) {
      params.set("paginationToken", token);
    }
    return `/kindle-library/search?${params.toString()}`;
  }
  function nextToken(reply) {
    const token = reply["paginationToken"] ?? "";
    if (typeof token !== "string") {
      throw new Error(UNREADABLE);
    }
    return token || null;
  }
  async function readPage(page, token) {
    const reply = asRecord(await page.fetchJson(listPath(token)));
    if (!reply || !Array.isArray(reply["itemsList"])) {
      throw new Error(UNREADABLE);
    }
    const items = asList(reply["itemsList"]).map(pickItem);
    return { items, next: nextToken(reply) };
  }
  async function collectKindle(page) {
    const items = [];
    let token = null;
    for (let count = 0; count < MAX_PAGES; count += 1) {
      const read = await readPage(page, token);
      items.push(...read.items);
      token = read.next;
      if (!token) {
        break;
      }
    }
    const list = { format: "hondana-import", version: 1 };
    return { ...list, store: "kindle", order: "recent", items };
  }
  var kindleSpec = {
    isLibraryPage: (page) => page.hostname === HOST,
    collect: collectKindle
  };

  // bookmarklet/desktop.ts
  var WRONG_PAGE = "ログインしたあと、本棚のページを開いてから読み込んでください";
  function resultOf(collected, emptyMessage) {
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
      return resultOf(await spec.collect(page), spec.emptyPageMessage);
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

  // bookmarklet/entry/collect-kindle.ts
  runCollector(kindleSpec);
})();
