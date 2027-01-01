"use strict";
var hondanaLook = (() => {
  var __defProp = Object.defineProperty;
  var __getOwnPropDesc = Object.getOwnPropertyDescriptor;
  var __getOwnPropNames = Object.getOwnPropertyNames;
  var __hasOwnProp = Object.prototype.hasOwnProperty;
  var __export = (target, all) => {
    for (var name in all)
      __defProp(target, name, { get: all[name], enumerable: true });
  };
  var __copyProps = (to, from, except, desc) => {
    if (from && typeof from === "object" || typeof from === "function") {
      for (let key of __getOwnPropNames(from))
        if (!__hasOwnProp.call(to, key) && key !== except)
          __defProp(to, key, { get: () => from[key], enumerable: !(desc = __getOwnPropDesc(from, key)) || desc.enumerable });
    }
    return to;
  };
  var __toCommonJS = (mod) => __copyProps(__defProp({}, "__esModule", { value: true }), mod);

  // store-scripts/entry/look.ts
  var look_exports = {};
  __export(look_exports, {
    readerLook: () => readerLook
  });

  // store-scripts/shared/reader-look.ts
  var LARGE = 4e4;
  function isLarge(width, height) {
    return width * height >= LARGE;
  }
  function insideOf(frame) {
    try {
      return frame.contentDocument ? [look(frame.contentDocument)] : [];
    } catch {
      return [];
    }
  }
  function drawnOn(page) {
    const canvases = [...page.querySelectorAll("canvas")];
    const images = [...page.querySelectorAll("img")];
    return canvases.filter((canvas) => isLarge(canvas.width, canvas.height)).length + images.filter((i) => isLarge(i.naturalWidth, i.naturalHeight)).length + page.querySelectorAll("svg image").length;
  }
  function look(page) {
    const frames = [...page.querySelectorAll("iframe")].flatMap(insideOf);
    const own = {
      drawn: drawnOn(page),
      text: page.querySelector("body")?.textContent.trim().length ?? 0
    };
    return frames.reduce(
      (sum, frame) => ({
        drawn: sum.drawn + frame.drawn,
        text: sum.text + frame.text
      }),
      own
    );
  }
  function readerLook(page, place) {
    return JSON.stringify({
      origin: place.origin,
      path: `/${place.pathname.split("/")[1] ?? ""}`,
      ready: page.readyState,
      ...look(page)
    });
  }
  return __toCommonJS(look_exports);
})();
