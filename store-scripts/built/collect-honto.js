"use strict";
(() => {
  // store-scripts/stores/honto/shelf-page.ts
  var PRODUCT = /\/pd_(\d+)\.html/;
  var SERIES = /\/pd-series_([\w-]+)\.html/;
  var COVER_ID = /\/(\d+)_\d+\.\w+$/;
  var COUNT = /([\d,]+)\s*件中\s*[\d,]+\s*件\s*[～〜~-]\s*([\d,]+)\s*件/;
  var NOT_OWNED = "未購入";
  function textOf(element) {
    return element ? element.textContent.replace(/\s+/g, " ").trim() : "";
  }
  function imageOf(area) {
    const image = area?.querySelector('img[src^="https://"]');
    return image?.getAttribute("src") ?? null;
  }
  function numberOf(text) {
    return Number((text ?? "").replaceAll(",", ""));
  }
  function hasMorePages(document) {
    const found = COUNT.exec(textOf(document.body));
    return found ? numberOf(found[2]) < numberOf(found[1]) : null;
  }
  function rowsOf(document) {
    const titles = [...document.querySelectorAll('[id^="dy_030_prdNm["]')];
    return titles.map((title) => {
      const place = title.id.slice(title.id.indexOf("["));
      const authors = document.querySelectorAll(`[id="dy_030_athrNm${place}"]`);
      return {
        href: title.getAttribute("href") ?? "",
        title: textOf(title),
        authors: [...authors].map(textOf),
        coverUrl: imageOf(document.getElementById(`dy_030_prdImgFlId${place}`))
      };
    });
  }
  function seriesOf(row) {
    return SERIES.exec(row.href)?.[1] ?? null;
  }
  function bookOf({ href, ...shown }) {
    return { id: PRODUCT.exec(href)?.[1] ?? null, ...shown };
  }
  function isOwned(tile) {
    return textOf(tile.querySelector(".my-shelf-status-icon")) !== NOT_OWNED;
  }
  function volumeOf(tile, authors) {
    const cover = imageOf(tile);
    return {
      id: COVER_ID.exec(cover ?? "")?.[1] ?? null,
      title: textOf(tile.querySelector(".my-shelf-series-box__title")),
      authors,
      coverUrl: cover?.replace("/45/60/", "/180/250/") ?? null
    };
  }
  function ownedVolumes(document, row) {
    const tiles = document.querySelectorAll('[id^="myShelfModalTooltip"]');
    return [...tiles].filter(isOwned).map((tile) => volumeOf(tile, row.authors));
  }

  // store-scripts/shared/page.ts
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
  function textOf2(response) {
    return reached(() => response.text());
  }
  async function jsonOf(response) {
    const text = await textOf2(response);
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
    const html = await textOf2(response);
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

  // store-scripts/stores/honto/shelf.ts
  var HOST = "honto.jp";
  var LOGIN_PATH = "/reg/login";
  var LIST_SIZE = 50;
  var MAX_PAGES = 200;
  var HALF_READ = "hontoの本棚を途中までしか読めませんでした。もう一度押してください";
  var EMPTY = "hontoの本棚に電子書籍が見つかりませんでした。hontoにログインしているか確かめて、もう一度押してください";
  async function readPages(page, pathOf) {
    const pages = [];
    for (let pageNumber = 1; pageNumber <= MAX_PAGES; pageNumber += 1) {
      const fetched = await page.fetchPage(pathOf(String(pageNumber)));
      if (fetched.path.startsWith(LOGIN_PATH)) {
        return { pages, end: "login" };
      }
      const more = hasMorePages(fetched.document);
      if (more === null) {
        break;
      }
      pages.push(fetched.document);
      if (!more) {
        return { pages, end: "complete" };
      }
    }
    return { pages, end: "cut-off" };
  }
  function shelfPath(pgno) {
    const view = { icl: "2", dsptp: "2", dspno: String(LIST_SIZE), pgno };
    return `/my/shelf.html?${new URLSearchParams(view).toString()}`;
  }
  async function readVolumes(page, srsid, row) {
    const { pages, end } = await readPages(page, (pgno) => {
      const params = new URLSearchParams({ srsid, srt: "0", pgno });
      return `/my/shelf/series.html?${params.toString()}`;
    });
    if (end === "login") {
      throw new LoginNeeded();
    }
    if (end !== "complete") {
      throw new Error(
        `「${row.title}」の巻を読めませんでした。もう一度押してください`
      );
    }
    const owned = pages.flatMap((document) => ownedVolumes(document, row));
    return owned.length > 0 ? owned : [bookOf(row)];
  }
  async function collectHonto(page) {
    const { pages, end } = await readPages(page, shelfPath);
    if (end === "login") {
      return { loginNeeded: true };
    }
    if (end === "cut-off" && pages.length > 0) {
      throw new Error(HALF_READ);
    }
    const items = [];
    for (const row of pages.flatMap(rowsOf)) {
      const series = seriesOf(row);
      const books = series ? await readVolumes(page, series, row) : [bookOf(row)];
      items.push(...books);
    }
    return { format: "hondana-import", version: 1, store: "honto", items };
  }
  var hontoSpec = {
    isLibraryPage: (page) => page.hostname === HOST,
    collect: collectHonto,
    emptyPageMessage: EMPTY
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

  // store-scripts/entry/collect-honto.ts
  runCollector(hontoSpec);
})();
