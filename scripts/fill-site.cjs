const fs = require('fs');
const path = require('path');

const [out, version, dmg, sha, macos, chip, dataDirs, date] = process.argv.slice(2);
const escape = (text) => text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const [year, month, day] = date.split('-').map(Number);
const href = `desktop/${encodeURIComponent(version)}/${encodeURIComponent(dmg)}`;
const places = dataDirs.split('|').map((dir) => `「${escape(dir)}」`).join('、');

const fills = {
  'index.html': [
    ['【価格と動作環境は公開時に確定】', `無料。動作を確かめた環境: macOS ${escape(macos)}（${escape(chip)}）`],
    ['<p>【公開時に、dmg ファイルへのリンク・版・ファイルの確かめ方（SHA-256）を入れる】</p>',
      `<p><a class="button" href="${href}" download>Mac版（${escape(version)}）をダウンロード</a></p>\n  <p class="small">ファイル: ${escape(dmg)}<br>SHA-256: <code>${escape(sha)}</code></p>`],
  ],
  'privacy.html': [
    ['【公開日を入れる】', `${year}年${month}月${day}日`],
    ['【配布時に、Mac でのデータの場所を書き足す】', `Mac では、アプリのデータは${places}にあります。`],
  ],
};

for (const [file, pairs] of Object.entries(fills)) {
  const target = path.join(out, file);
  let text = fs.readFileSync(target, 'utf8');
  for (const [mark, value] of pairs) {
    if (!text.includes(mark)) {
      console.error(`${file} に「${mark}」がありません`);
      process.exit(1);
    }
    text = text.split(mark).join(value);
  }
  fs.writeFileSync(target, text);
}
