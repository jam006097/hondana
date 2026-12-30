# 公開手順（Cloudflare Pages、Ki の Mac で）

決定: 2026-12-30 Ki が「Mac のセッションで置く」を選択。APIトークンはリポジトリにもクラウドのセッションにも置かない。

## 初回だけ
1. Rust と Trunk を入れる: `rustup target add wasm32-unknown-unknown`、`cargo install --locked trunk`
2. `git clone https://github.com/jam006097/hondana ~/work/hondana`
3. `npx wrangler@4 login` を実行し、開いたブラウザで Ki 本人が Cloudflare にログインして許可する。

## 毎回
```sh
cd ~/work/hondana && git pull && bash scripts/deploy.sh
```

`scripts/deploy.sh` は、未コミットの変更がないこと → `verify.sh` がすべて緑 → ビルド → CSP のハッシュ確認、の順に確かめてから `wrangler pages deploy` で置く。初回はプロジェクト `hondana` が作られる。URL は wrangler が表示する `https://<名前>.pages.dev`。

## 置いたあとに確かめること
- アプリのURLを開き、レスポンスヘッダーに `Content-Security-Policy` が付いていること。
- Kindle の本棚ページと Kobo のライブラリページで、それぞれのブックマークレットを押して一覧が届くこと（Ki のログインが要る）。
