"use strict";
(() => {
  // bookmarklet/page.ts
  function asRecord(value) {
    return typeof value === "object" && value !== null ? value : null;
  }
  function errorText(error) {
    return error instanceof Error ? error.message : String(error);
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

  // bookmarklet/kobo-reader.ts
  var LINK_PATH = "/e-book/kobo/library/web-api/webreaderAuthLink";
  var READER_DOMAIN = ".kobo.com";
  var REPLY_OK = "00";
  var NOT_READABLE = "この本はブラウザでは開けませんでした。小説などの文字の本は、楽天Koboのアプリで読んでください。漫画や雑誌なのに開かない時は「楽天Koboにログイン」でログインし直してください";
  async function findKoboReader(page, productId) {
    const reply = asRecord(await page.postJson(LINK_PATH, { productId }));
    const result = asRecord(reply?.["result"]);
    const link = result?.["resultCode"] === REPLY_OK ? officialLink(result["url"], READER_DOMAIN) : null;
    return link ? { link } : { reason: NOT_READABLE };
  }
  function koboReaderPage() {
    return {
      postJson: async (path, body) => {
        const response = await window.fetch(path, {
          method: "POST",
          headers: { "Content-Type": "application/json; charset=utf-8" },
          body: JSON.stringify(body)
        });
        return await response.json();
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

  // bookmarklet/entry/read-kobo.ts
  runReader(() => findKoboReader(koboReaderPage(), HONDANA_BOOK_ID));
})();
