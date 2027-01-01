# 更新ファイルの公開手順（Cloudflare Pages、Ki の Mac で）

Web版は 2026-12-31 にやめた（[ADR-0018](adr/0018-desktop-only.md)）。Cloudflare Pages のプロジェクト `hondana`（https://hondana-efk.pages.dev）は、デスクトップ版の更新確認が見る `/desktop/latest.json` と更新ファイルを置くためだけに残す。プロジェクトを消すと、入っているアプリが更新を確かめられなくなる。

決定: 2026-12-30 Ki が「Mac のセッションで置く」を選択。APIトークンはリポジトリにもクラウドのセッションにも置かない。

## 置くもの
- 配布ページ: `site-draft/` を `scripts/build-site.sh` が版の情報で埋めて作る。
- `updates-site/_headers`: 案内ページを検索に出さない設定と、何も読み込ませない CSP。
- `~/.hondana-releases/desktop/`: `scripts/release-desktop.sh` が作った更新ファイルと `latest.json`。まだ無ければ案内だけを置く。

## 毎回
```sh
cd ~/work/hondana && git pull && bash scripts/deploy-updates.sh
```

`scripts/deploy-updates.sh` は、未コミットの変更がないことを確かめ、上のものを1つのフォルダにまとめて `wrangler pages deploy` で置く。置くたびにサイトの中身はまるごと入れ替わるので、Web版の画面はここで消える。

## 置いたあとの確認（自動）
- `deploy-updates.sh` が、配布ページと `latest.json` に新しい版が出るまで待ち、一つ前の版のアプリが本当に更新できるか（`published-update-check.sh`）まで確かめる。落ちたら失敗として終わる。
- Cloudflare Pages は置いた回ごとの専用アドレス（`https://<英数字>.hondana-efk.pages.dev`）を残す。古いWeb版を完全に消すには、その回を Cloudflare で削除する（Ki の判断）。

## 初回だけ（済み）
1. `npx wrangler@4 login` を実行し、開いたブラウザで Ki 本人が Cloudflare にログインして許可する。`npx wrangler@4 whoami` でログイン済みと出るなら不要。
2. プロジェクト `hondana` は 2026-12-30 に作成済み。
