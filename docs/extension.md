# 拡張機能の試し方（Ki の Mac の Chrome）

## 入れる（最初の1回）
1. フォルダを作る: `bash scripts/extension.sh`（`dist/extension` にできる）
2. Chrome で `chrome://extensions` を開き、右上の「デベロッパー モード」をオンにする。
3. 「パッケージ化されていない拡張機能を読み込む」を押し、`~/work/hondana/dist/extension` を選ぶ。
4. https://hondana-efk.pages.dev を開き直す。

## 使う
「Kindleの本棚を取り込む」か「楽天Koboの本棚を取り込む」を押す。開いたタブでログインすると、自動で本が並び、そのタブは閉じる。

## 直した時
`bash scripts/extension.sh` のあと、`chrome://extensions` で再読み込みの矢印を押し、アプリのページも開き直す。

## うまくいかない時
アプリの「取り込む」の下に出た文言と、開いたタブがどのページで止まったかを伝える。
