"use strict";
(() => {
  // bookmarklet/page.ts
  function asRecord(value) {
    return typeof value === "object" && value !== null ? value : null;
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

  // bookmarklet/open-book.ts
  function resultOf(finding) {
    return "login" in finding ? { state: "login" } : { state: "failed", message: finding.reason };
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
      const message = `本を開けませんでした: ${errorText(error)}`;
      slot.__hondanaDesktopResult = { state: "failed", message };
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

  // bookmarklet/honto-reader.ts
  var SHELF_PATH = "/my/shelf.html";
  var REQUEST_PATH = "/view_interface.php";
  var LOGIN_PATH = "/reg/login";
  var READER_DOMAIN = ".web-viewer.honto.jp";
  var NAME = /['"]?(\w+)['"]?/.source;
  var SHELF_NAME = /['"]([\w.]*MemDisplayMyBookShelf\w*)['"]/.source;
  var SHELF_BLOCK = new RegExp(
    [
      /blockData\[['"]?\w+['"]?\]\s*=\s*\{\s*/.source,
      `['"]?blockId['"]?\\s*:\\s*${NAME}\\s*,\\s*`,
      `['"]?className['"]?\\s*:\\s*${SHELF_NAME}`
    ].join("")
  );
  var FORM = "application/x-www-form-urlencoded; charset=UTF-8";
  var NOT_READABLE = "この本はブラウザでは開けませんでした。hontoの「ブラウザで読む」に対応していない本は、hontoのアプリで読んでください";
  function shelfBlock(document) {
    const scripts = [...document.querySelectorAll("script:not([src])")];
    const code = scripts.map((script) => script.textContent).join("\n");
    const [, blockId, className] = SHELF_BLOCK.exec(code) ?? [];
    return blockId && className ? { blockId, className } : null;
  }
  function linkIn(reply) {
    try {
      return officialLink(asRecord(JSON.parse(reply))?.["url"], READER_DOMAIN);
    } catch {
      return null;
    }
  }
  async function askReader(page, document, prdId) {
    const block = shelfBlock(document);
    if (!block) {
      return null;
    }
    const wish = { browserViewer: "1", prdId, isPart: "true" };
    const fields = { ...wish, noResponse: "false", ...block };
    return linkIn(await page.postForm(REQUEST_PATH, fields));
  }
  async function findHontoReader(page, productId) {
    const atOnce = await askReader(page, page.document, productId);
    if (atOnce) {
      return { link: atOnce };
    }
    const shelf = await page.fetchPage(SHELF_PATH);
    if (shelf.path.startsWith(LOGIN_PATH)) {
      return { login: true };
    }
    const link = await askReader(page, shelf.document, productId);
    return link ? { link } : { reason: NOT_READABLE };
  }
  function hontoReaderPage() {
    return {
      ...browserPage(),
      postForm: async (path, fields) => {
        const response = await window.fetch(path, {
          method: "POST",
          headers: { "Content-Type": FORM },
          body: new URLSearchParams(fields).toString()
        });
        return response.text();
      }
    };
  }

  // bookmarklet/desktop.ts
  function desktopProbe(slot) {
    return JSON.stringify(slot.__hondanaDesktopResult ?? null);
  }
  function installProbe(slot) {
    slot.__hondanaDesktopProbe = () => desktopProbe(slot);
  }

  // bookmarklet/entry/run.ts
  function runReader(find) {
    installProbe(window);
    void openBook(window, find, goTo);
  }

  // bookmarklet/entry/read-honto.ts
  runReader(() => findHontoReader(hontoReaderPage(), HONDANA_BOOK_ID));
})();
