"use strict";
(() => {
  // store-scripts/shared/page.ts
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

  // store-scripts/stores/kindle/shelf.ts
  var HOST = "read.amazon.co.jp";
  var PAGE_SIZE = 50;
  var MAX_PAGES = 400;
  var SAMPLE = /sample/i;
  var HALF_READ = "Kindleの本棚が長すぎて、途中までしか読めませんでした。本棚は前のままです";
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
        const list = { format: "hondana-import", version: 1 };
        return { ...list, store: "kindle", order: "recent", items };
      }
    }
    throw new Error(HALF_READ);
  }
  var kindleSpec = {
    isLibraryPage: (page) => page.hostname === HOST,
    collect: collectKindle
  };

  // store-scripts/shared/desktop.ts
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

  // store-scripts/entry/run.ts
  function runCollector(spec) {
    installProbe(window);
    void collectForDesktop(window, browserPage(), spec);
  }

  // store-scripts/entry/collect-kindle.ts
  runCollector(kindleSpec);
})();
