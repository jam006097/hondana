import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';

type Fill = [mark: string, value: string];

function given(place: number): string {
  const value = process.argv[place + 2];
  if (value === undefined) {
    throw new Error(`引数が足りません: ${String(place + 1)}番目`);
  }
  return value;
}

function escaped(text: string): string {
  return text
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;');
}

function dayOf(date: string): string {
  const [year, month, day] = date
    .split('-')
    .map((part) => String(Number(part)));
  return `${year ?? ''}年${month ?? ''}月${day ?? ''}日`;
}

function indexFills(): Fill[] {
  const [version, dmg, sha] = [given(1), given(2), given(3)];
  const [macos, chip] = [given(4), given(5)];
  const place = [version, dmg].map(encodeURIComponent).join('/');
  const link = `<a class="button" href="desktop/${place}" download>Mac版（${escaped(version)}）をダウンロード</a>`;
  const check = `<p class="small">ファイル: ${escaped(dmg)}<br>SHA-256: <code>${escaped(sha)}</code></p>`;
  return [
    [
      '【価格と動作環境は公開時に確定】',
      `無料。動作を確かめた環境: macOS ${escaped(macos)}（${escaped(chip)}）`,
    ],
    [
      '<p>【公開時に、dmg ファイルへのリンク・版・ファイルの確かめ方（SHA-256）を入れる】</p>',
      `<p>${link}</p>\n  ${check}`,
    ],
  ];
}

function privacyFills(): Fill[] {
  const folders = given(6).split('|');
  const places = folders.map((folder) => `「${escaped(folder)}」`).join('、');
  return [
    ['【公開日を入れる】', dayOf(given(7))],
    [
      '【配布時に、Mac でのデータの場所を書き足す】',
      `Mac では、アプリのデータは${places}にあります。`,
    ],
  ];
}

function fill(file: string, fills: Fill[]): void {
  const target = path.join(given(0), file);
  let text = readFileSync(target, 'utf8');
  for (const [mark, value] of fills) {
    if (!text.includes(mark)) {
      throw new Error(`${file} に「${mark}」がありません`);
    }
    text = text.split(mark).join(value);
  }
  writeFileSync(target, text);
}

fill('index.html', indexFills());
fill('privacy.html', privacyFills());
