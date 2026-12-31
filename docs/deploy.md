# 更新ファイルの公開手順（Cloudflare Pages、Ki の Mac で）

Web版は 2026-12-31 にやめた（[ADR-0018](adr/0018-desktop-only.md)）。Cloudflare Pages のプロジェクト `hondana`（https://hondana-efk.pages.dev）は、デスクトップ版の更新確認が見る `/desktop/latest.json` と更新ファイルを置くためだけに残す。プロジェクトを消すと、入っているアプリが更新を確かめられなくなる。

決定: 2026-12-30 Ki が「Mac のセッションで置く」を選択。APIトークンはリポジトリにもクラウドのセッションにも置かない。

## 置くもの
- `updates-site/index.html`: 「デスクトップ版だけになりました」という短い案内。
- `updates-site/_headers`: 案内ページを検索に出さない設定と、何も読み込ませない CSP。
- `~/.hondana-releases/desktop/`: `scripts/release-desktop.sh` が作った更新ファイルと `latest.json`。まだ無ければ案内だけを置く。

## 毎回（Ki の確認を取ってから）
```sh
cd ~/work/hondana && git pull && bash scripts/deploy-updates.sh
```

`scripts/deploy-updates.sh` は、未コミットの変更がないことを確かめ、上のものを1つのフォルダにまとめて `wrangler pages deploy` で置く。置くたびにサイトの中身はまるごと入れ替わるので、Web版の画面はここで消える。

## 置いたあとに確かめること
- https://hondana-efk.pages.dev を開くと案内の文だけが出る（本棚の画面が出ない）。
- 更新ファイルを置いた回は、https://hondana-efk.pages.dev/desktop/latest.json が新しい版を返す。まだ無い回は、Cloudflare が無いアドレスにも案内ページを返すため、アプリは更新の確認に失敗して「更新なし」と同じ扱いになる（2026-12-31 に Mac で確認。アプリでの動きはコードを読んだ限り）。
- Cloudflare Pages は置いた回ごとの専用アドレス（`https://<英数字>.hondana-efk.pages.dev`）を残す。古いWeb版を完全に消すには、その回を Cloudflare で削除する（Ki の判断）。

## 初回だけ（済み）
1. `npx wrangler@4 login` を実行し、開いたブラウザで Ki 本人が Cloudflare にログインして許可する。`npx wrangler@4 whoami` でログイン済みと出るなら不要。
2. プロジェクト `hondana` は 2026-12-30 に作成済み。
