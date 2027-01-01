# 電子書籍まとめ本棚（hondana）開発ルール

このファイルは毎回の指示を省くための決定事項。ここに書いてあることは聞き直さずに守る。

## 目的
- KindleとKoboに分かれた電子書籍を、1つの本棚に整列して表示し直す**ビューアプリ**。データ収集アプリではない。読むのは各ストアの公式アプリ・リーダー。
- 形はデスクトップ版（Tauri、アプリ内の窓でストアにログインして公式の本棚ページから読む。`docs/desktop.md`）だけ。Web版は 2026-12-31 にやめた（ADR-0018）。Cloudflare Pages はデスクトップ版の更新ファイル置き場としてだけ使う。
- この開発は「AIがクラウド中心で、人の手をできるだけ介さずに開発するとどうなるか」の実験でもある。人の手が要った場面・詰まった点は `docs/experiment-log.md` に1行ずつ残す。

## 変えない方針（ADRで決定済み）
- パスワード・ログイン情報・個人情報は一切扱わない、保存しない（ADR-0002）。アプリだけでなく、配布ページ・アンケート・問い合わせの仕組みも含めて、人の個人情報を集めたり持ったりしない（ADR-0029）。
- サーバーを持たない。更新ファイルは Cloudflare Pages の無料枠に置く（ADR-0002・0018）。
- 本の一覧はこのパソコンの外へ送らない。
- クリーンアーキテクチャ。依存は web → adapters → application → domain の一方向（ADR-0001）。
- UIとロジックを分離する。web クレートは画面の結線だけ。文言・判定・並べ替えは adapters::presenter か domain（ADR-0001）。
- デスクトップ版はストアごとの窓で Ki が公式ページに直接ログインし、読み込みボタンを押した時だけ、本棚のオリジンで固定の JS を動かして一覧を読む。ストアの窓にはアプリのコマンドの権限も常駐のスクリプトも与えない（ADR-0007。手元データを読む ADR-0006 は置き換え済み）。
- デスクトップ版はログイン状態を WebView 自身の保存に任せてこのパソコンに残し、本棚の一覧の保存は初期値オン。アプリのコードはログインの情報（Cookie・入力内容）に触れない（ADR-0008）。
- 検査をすべて通った新しい版は、確認を待たずに公開し、公開した後に知らせる（2027-01-01、Ki。ADR-0028）。公開範囲や配り方を変える時（リポジトリの公開設定、置き場所、有料にするなど）は、Ki の確認を取ってから。
- 名前は「電子書籍まとめ本棚」（`presenter::APP_NAME`）。見た目は Apple 風のシンプルさ: 本棚が主役、半透明の上の帯、丸い部品、差し色1色（ADR-0012 と 2026-12-31 の改訂）。迷いそうな所には「？」（`HelpTopic`）を置き、説明は160字以内（ADR-0012）。
- 本棚は最近開いた順で始める（ADR-0014）。アプリで開いた本はすぐ先頭へ。サンプルは初め隠し、買った本があれば出さない（ADR-0020）。デスクトップ版は本をアプリ内の窓ですぐ開く（ADR-0015）。アプリは自分から本の一覧を読み直さない。新しく買った本や別の端末で読んだ順は「一覧を更新」を押した時だけ読み直す（ADR-0021）。
- ストアは Kindle・楽天Kobo・honto の3つ（honto は ADR-0016・0020）。ストアを足す時は domain の `Store` から足し、コンパイラが示す所を全部埋める。
- 速さは `scripts/speed.sh`（verify で実行）と `e2e/speed.test.ts` の上限で守る。遅くなったら上限を緩めず、原因を直す（ADR-0017）。
- 依存のライセンスは `about.toml` で認めた許容型だけ。依存が変わったら `bash scripts/licenses.sh` で一覧を作り直してコミットする（ADR-0013。verify が検出）。
- 自分のコードは GPL-3.0-or-later（LICENSE、ADR-0025）。依存は GPL と両立するものだけ。外の人のコードを取り込む前に Ki に聞く（有料のスマホ版を Ki だけが出せるようにするため）。

## 開発の進め方（毎回これで進める）
1. `docs/test-list.md` にテストを書き出す（t-wada流TDD）。
2. 1つ選び、失敗するテストを書いて落ちることを確かめる（赤）。
3. 通す最小の実装（緑）→ リファクタリング。
4. 機能ごとに必ず `.claude/skills/quality-gate` を通す（テストの妥当性確認 → テストのリファクタリング → コードのリファクタリング → アーキテクチャのリファクタリング → レビュー → セキュリティレビュー）。結果は `docs/reviews/` に残す。
5. 設計判断をしたら `docs/adr/` に ADR を足す（`.claude/skills/adr`）。
6. 失敗やレビュー指摘は、二度と起きないよう型・lint・テスト・`scripts/check-constraints.sh` のどれかで機械的に防ぐ（`.claude/skills/failure-to-guard`）。文章のルールを足すのは最後の手段。
7. `bash scripts/verify.sh` が「すべて緑」になるまで完了と言わない。
8. 読み方・開き方・窓を変えたら、Mac で `bash scripts/live-check.sh` を通し、別のサブエージェントの確認とレビューを受けてから完了と言う（ADR-0020、quality-gate の7・8）。

## 制約（Lauren Tan流: 文章より仕組みで守る）
- **機能とテストはセット。テストで証明できない機能は出さない。** 画面・メニュー・更新・再起動のような OS との境目も、本物のアプリで自動で確かめてから出す。「試していません」と書いて出すことはしない。確かめる手段が作れない機能は、作る前に Ki に言って、外すか決める（ADR-0028）。
  - 製品コードを変えてテストの変更が1つも無いコミットは止まる（`scripts/paired-tests.sh`）。
  - `docs/reviews/` に確かめていない所が残る版と、テスト一覧が終わっていない版は作れない（`scripts/proof-check.sh`）。
  - 本物のアプリで「更新して再起動」が通った版だけを公開できる（`scripts/update-check.sh`、`deploy-updates.sh` が照合）。
- 静的解析の警告はエラーとして扱う（Rust・clippy・TypeScript・シェル・実物確認の部品。検出）。
- 1つの関数は24行まで、1行は80桁まで（日本語は2桁。長い日本語の文言と URL だけ例外）、複雑さ（循環的複雑度）は7まで。製品もテストも同じ。シェルは対象外（ADR-0026、検出）。
- テストカバレッジは、中核（domain・application・adapters）とストアの窓のプログラムで90%以上（Rust は行・関数・領域、TypeScript は行・関数・分岐）。画面と窓の殻は E2E と実物確認で守る（ADR-0026、検出）。
- JavaScript は書かない。TypeScript で書き、`any` と型の黙らせは使わない（検出）。
- コメント禁止。意図は名前・型・テストで表す（check-constraints が検出）。
- 製品コードで `#[allow]` / `#[expect]` を書かない（検出）。テストでは `unwrap`・`expect`・添字を使ってよい（`clippy.toml`。失敗はテストの失敗として出る）。
- clippy pedantic と unwrap/expect/panic/indexing 禁止を deny（Cargo.toml の workspace.lints）。
- 不正な状態は型で作れなくする（Title, HttpsUrl, Percent などの newtype、空にならない ShelfEntry）。
- 画面の文言はすべて `adapters::presenter`（`Words` ほか）に置く。web と desktop のコードに日本語を書かない（検出）。
- 通信・解析のクレートと `fetch` などをアプリに入れない（検出）。ストアの窓で動かす JS は同じオリジンへの取得だけ。例外はデスクトップ版の更新確認1か所だけ（ADR-0009、Tauri の updater 経由）。
- 外から来たURLは https とホストの許可リストで検証してから画面に出す。許可リストは domain の `Store` にあり、`Holding` は公式ページ以外へのリンクでは作れない。
- ストアの窓で動かす JS（`bookmarklet/`）は外部のコードを読み込まず、ストアと同じオリジン以外へ通信しない（検出）。
- テスト用の本のデータは `crates/testkit` のビルダーで作る。testkit は `[dev-dependencies]` だけ（検出）。書名・著者名は架空のもの（実在の本の名前も使わない）。

## セキュリティの更新（ADR-0009）
- Dependabot が毎週月曜に更新のプルリクエストを作る。GitHub Actions の `security-audit` が週1回と `Cargo.lock` の変更時に脆弱性を照合する（無料枠を守るため、Actions で全テストは回さない）。
- Dependabot のプルリクエストを取り込む時は、ブランチを取ってきて `bash scripts/verify.sh` が「すべて緑」になってからマージする。赤なら直すか、理由を書いて閉じる。
- ワークフローは権限を読むだけにし、`timeout-minutes` を付け、秘密情報を使わない（検出）。
- デスクトップ版は起動時に `https://hondana-efk.pages.dev/desktop/latest.json` を確かめ、押した時だけ更新する。新しい版を出す時は、`tauri.conf.json` の version を上げてコミットし、Mac で `scripts/release-desktop.sh` → `scripts/deploy-updates.sh`。
- 更新の署名の秘密鍵は Ki の Mac の `~/.tauri/hondana-updater.key` だけ。リポジトリ・共有フォルダ・会話に出さない（検出）。公開鍵は `crates/desktop/updater.pub`。

## 開発環境（ADR-0010）
- 開発（ビルド・整形・lint・テスト・コミット前の検査）は、クラウドと同じ Ubuntu 24.04 の Docker の中で行う。Mac では `bash scripts/docker.sh <コマンド>`（例: `bash scripts/docker.sh cargo test -p hondana-domain`）。手順は `docs/docker.md`。
- `scripts/verify.sh` とコミット前フックは、Mac で実行しても自動で Docker の中で動く。スクリプトは Linux（GNU）の書き方でよく、Mac 用の書き分けはしない。
- Mac で直接動かすのは、デスクトップ版の起動（`cargo tauri dev`）、署名と版作り（`updater-keygen.sh`・`release-desktop.sh`）、実物確認（`live-check.sh`・`update-check.sh`・`published-update-check.sh`）、公開（`deploy-updates.sh`）、git の push だけ。
- Docker に見せるのは hondana のフォルダだけ。`~/.tauri`（署名の秘密鍵）は渡さない。

## コマンド
- 作業を始める前に一度: `bash scripts/install-hooks.sh`（fmt・制約・clippy・テストが通らないとコミットできなくなる）
- 全部まとめて検証: `bash scripts/verify.sh`（fmt, 制約とその自己テスト, 桁・行数・複雑さ, TypeScript の型と lint, clippy, test, wasm, カバレッジ, 画面テスト, 速さ, 起動確認, ライセンス一覧, cargo-audit）
- 一部だけ確かめる: `scripts/limits.sh`（桁・行数・複雑さ）、`scripts/typescript.sh`（型・lint・組み立てのずれ）、`scripts/coverage.sh`（カバレッジ）。いずれも `bash scripts/docker.sh bash …`
- テストの強さを確かめる: `bash scripts/mutants.sh`（cargo-mutants。等価ミュータントは `docs/equivalent-mutants.txt`）
- 本物のストアで本が開くか確かめる: `bash scripts/live-check.sh`（Mac だけ。ログインあり・なし・つながらない時の起動と、本物のメニューを確かめる。開発版は閉じてから、配布版は開いたままでよい。書名は出さない）
- 更新を本物で確かめる: `bash scripts/update-check.sh`（Mac だけ。古い版のアプリが、作った版をダウンロードし、署名を確かめ、入れ替わって再起動するまで。改ざん・途中で止まるダウンロードも。`release-desktop.sh` の最後でも実行）。公開の後は `bash scripts/published-update-check.sh <一つ前の版>` で、配った版そのものが更新できるか確かめる
- 依存の脆弱性: `cargo audit`（verify.sh の最後でも実行。脆弱性が出たら依存を上げる。保守終了の警告は経過観察）
- デスクトップ版の画面用ビルド: `bash scripts/build-desktop-frontend.sh`、起動確認: `bash scripts/desktop-smoke.sh`（Linux では仮想ディスプレイで15秒起動）
- 配布ページと更新ファイルを置く: `bash scripts/deploy-updates.sh`（Ki の Mac で。ページは `site-draft/` を `scripts/build-site.sh` が版の情報で埋めて作る。ヘッダーは `updates-site/_headers`）
- 共有フォルダ上ではビルド成果物を実行できないので、`CARGO_TARGET_DIR` は `$HOME/.hondana-target`（スクリプトが設定する）。

## 構成
- `crates/domain`: 本・所有・名寄せ・並べ替え、ストアの公式ホスト。外部依存なし。
- 本とシリーズをどう1つにまとめるかの要件と言葉は `docs/domain/shelf-grouping.md`。まとめ方を変える時は、先にこの文書の決まりを直し、その決まりのテストを書いてから実装する（文書が指すテストが無いと検査が落ちる）。
- `crates/testkit`: テスト専用の本のビルダー。
- `crates/application`: ユースケース（取り込む・見る・空にする）と保存先のトレイト。
- `crates/adapters`: 受け渡しJSONの解析、ストアとの一致の検証、保存用JSON、presenter（画面用の文言とモデル。`presenter/` に本棚・選択肢・知らせ・「？」・文言を分ける）。
- `crates/web`: デスクトップ版の画面（Leptos、CSR）。部品は `app/`（状態・「？」・帯・読み込み・設定・本棚・道具の列・選択肢・シリーズ・カード）に分ける。端末内保存は `device_storage.rs` だけが localStorage に触れる。`desktop_bridge.rs` が Tauri を呼ぶ。
- `crates/desktop`: Tauri の殻。コマンドは `build.rs` の AppManifest で宣言したものだけで、 `main` の窓にだけ許す。ストアの窓に常駐のスクリプトを入れない。ファイル操作・通信・シェルのプラグインは入れない（いずれも検出）。
- `crates/adapters/src/desktop.rs`: 結果の読み取り（`read_probe`）。ストアの窓で動かす JS の組み立ては `desktop/program.rs`。`examples/write_collectors.rs` が同じ JS を書き出し、`e2e/collector.test.ts` が jsdom で実行して確かめる。
- `bookmarklet/`: デスクトップ版のストアの窓で動く小さな TypeScript（Node のテスト付き。名前は Web版の名残）。`kindle.ts` / `kobo.ts` / `honto.ts`（ページの読み取りは `honto-shelf.ts`）が一覧の読み方、`*-reader.ts` と `open-book.ts` が本の開き方、`desktop.ts` が結果を置く部分、`page.ts` がブラウザとの境目、`entry/` が入口。`built/` は `bash scripts/docker.sh bash scripts/build-store-scripts.sh` で作る JS で、手で直さずコミットする（ずれると検査が落ちる）。
- `e2e/`: ビルドした画面を jsdom で動かす画面テスト（TypeScript）。操作は `harness.ts`、まねた窓は `fake-window.ts`、まねたストアのページは `store-page.ts`。
