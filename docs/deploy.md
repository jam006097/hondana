# 公開手順（Cloudflare Pages、Ki の Mac で）

公開先: https://hondana-efk.pages.dev （2026-12-30 に初回公開）

決定: 2026-12-30 Ki が「Mac のセッションで置く」を選択。APIトークンはリポジトリにもクラウドのセッションにも置かない。

## 初回だけ
1. Rust と Trunk を入れる: `rustup target add wasm32-unknown-unknown`、`cargo install --locked trunk`
2. `git clone https://github.com/jam006097/hondana ~/work/hondana`
3. `npx wrangler@4 login` を実行し、開いたブラウザで Ki 本人が Cloudflare にログインして許可する。`npx wrangler@4 whoami` でログイン済みと出るなら不要。
4. プロジェクトを作る: `npx wrangler@4 pages project create hondana --production-branch main`。AIエージェントから実行すると Workers に振り替えられるので、このコマンドにだけ `--force` を付ける（従来の Pages に作る指定）。2026-12-30 に作成済み。

## 毎回
```sh
cd ~/work/hondana && git pull && bash scripts/deploy.sh
```

`scripts/deploy.sh` は、未コミットの変更がないこと → `verify.sh` がすべて緑 → ビルド → CSP のハッシュ確認、の順に確かめてから `wrangler pages deploy` で置く。プロジェクトがないと止まるので、初回の手順4で先に作っておく。wrangler が最後に表示する `https://<英数字>.hondana-efk.pages.dev` はその回だけの確認用で、公開先は上の URL。

## 置いたあとに確かめること
- アプリのURLを開き、レスポンスヘッダーに `Content-Security-Policy` が付いていること。
- Kindle の本棚ページと Kobo のライブラリページで、それぞれのブックマークレットを押して一覧が届くこと（Ki のログインが要る）。
