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
- フォルダが層。参照してよい向きは `scripts/layer-rules.ts` の表だけ（クレート・モジュール・TypeScript のフォルダ）。新しいフォルダやモジュールは先に表へ足す。逆向きを許す前に、共通の部分を下の層へ移す（ADR-0030、検出）。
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
8. 窓の殻は `verify.sh` の中の「にせのストア」（仮想画面・ログイン不要）で毎回確かめる。ストアの読み方・開き方を変えた時だけ Mac で `bash scripts/live-check.sh`（本物のストア、Ki のログインを使う。読み込みと本を開く窓の処理を変えた時は、版を出す前に1回）、版を出す前は `bash scripts/shell-check.sh`（Mac の窓・メニュー・Dock、ログイン不要）を通す。その後、別のサブエージェントの確認とレビューを受けてから完了と言う（ADR-0031）。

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
- ストアの窓で動かす JS（`store-scripts/`）は外部のコードを読み込まず、ストアと同じオリジン以外へ通信しない（検出）。
- テスト用の本のデータは `crates/testkit` のビルダーで作る。testkit は `[dev-dependencies]` だけ（検出）。書名・著者名は架空のもの（実在の本の名前も使わない）。

## セキュリティの更新（ADR-0009）
- Dependabot が毎週月曜に更新のプルリクエストを作る。GitHub Actions の `security-audit` が週1回と `Cargo.lock` の変更時に脆弱性を照合する。
- GitHub Actions の `ci` が、どのブランチのプッシュでも PR でも `scripts/verify.sh` の中身を全部回し、macOS で署名なしの app と dmg を作って確かめる（ADR-0039。公開リポジトリの標準ランナーは無料）。本物のストアでの確認は対象外で、Mac で行う。公開は自動にしない。
- Dependabot のプルリクエストを取り込む時は、ブランチを取ってきて `bash scripts/verify.sh` が「すべて緑」になってからマージする。赤なら直すか、理由を書いて閉じる。
- ワークフローは権限を読むだけにし、`timeout-minutes` を付け、秘密情報を使わない。外部の部品はコミットの値で固定し、`pull_request_target`・`workflow_run` を使わず、checkout は `persist-credentials: false`（検出）。
- デスクトップ版は起動時に `https://hondana-efk.pages.dev/desktop/latest.json` を確かめ、押した時だけ更新する。新しい版を出す時は、`tauri.conf.json` の version を上げてコミットし、Mac で `scripts/release-desktop.sh` → `scripts/deploy-updates.sh`。
- 更新の署名の秘密鍵は Ki の Mac の `~/.tauri/hondana-updater.key` だけ。リポジトリ・共有フォルダ・会話に出さない（検出）。公開鍵は `crates/desktop/updater.pub`。

## 開発環境（ADR-0010）
- 開発（ビルド・整形・lint・テスト・コミット前の検査）は、クラウドと同じ Ubuntu 24.04 の Docker の中で行う。Mac では `bash scripts/docker.sh <コマンド>`（例: `bash scripts/docker.sh cargo test -p hondana-domain`）。手順は `docs/docker.md`。
- `scripts/verify.sh` とコミット前フックは、Mac で実行しても自動で Docker の中で動く。スクリプトは Linux（GNU）の書き方でよく、Mac 用の書き分けはしない。
- Mac で直接動かすのは、デスクトップ版の起動（`cargo tauri dev`）、署名と版作り（`updater-keygen.sh`・`release-desktop.sh`）、実物確認（`live-check.sh`・`shell-check.sh`・`update-check.sh`・`published-update-check.sh`）、公開（`deploy-updates.sh`）、git の push だけ。
- Docker に見せるのは hondana のフォルダだけ。`~/.tauri`（署名の秘密鍵）は渡さない。

## コマンド
- 作業を始める前に一度: `bash scripts/install-hooks.sh`（fmt・制約・clippy・テストが通らないとコミットできなくなる）
- ふだんのテスト: `bash scripts/quick.sh`（Rust・ストアの窓のプログラム・画面テストだけ。数秒）
- 全部まとめて検証: `bash scripts/verify.sh`（規則と型と lint、検査の自己テスト、Rust のテストとカバレッジ、画面テスト、にせのストアでの本物のアプリ、ライセンスと脆弱性を同時に動かし、最後に速さを単独で測る。出てこない道具があれば落ちる）
- 一部だけ確かめる: `scripts/limits.sh`（桁・行数・複雑さ）、`scripts/typescript.sh`（型・lint・組み立てのずれ）、`scripts/coverage.sh`（カバレッジ）。いずれも `bash scripts/docker.sh bash …`
- テストの強さを確かめる: `bash scripts/mutants.sh`（cargo-mutants。等価ミュータントは `docs/equivalent-mutants.txt`）。ストアの窓のプログラムは `bash scripts/docker.sh node scripts/mutants-ts.ts`（等価は `docs/equivalent-mutants-ts.txt`）
- 本物のアプリを画面を出さずに確かめる: `bash scripts/fake-store-check.sh`（Docker の仮想画面と、`e2e/store-replies.ts` のにせのストア。決めていない通信があれば落ちる）
- 本物のストアで本が開くか確かめる: `bash scripts/live-check.sh`（Mac だけ。Ki のログインを使うので、`store-scripts` や読み取りを変えた時だけ。書名は出さない）
- Mac の窓・メニュー・Dock・つながらない時の起動を確かめる: `bash scripts/shell-check.sh`（Mac だけ。ログイン不要で、ふだんの本棚のデータも使わない。版を出す前に必須）
- 更新を本物で確かめる: `bash scripts/update-check.sh`（Mac だけ。古い版のアプリが、作った版をダウンロードし、署名を確かめ、入れ替わって再起動するまで。改ざん・途中で止まるダウンロードも。`release-desktop.sh` の最後でも実行）。公開の後は `bash scripts/published-update-check.sh <一つ前の版>` で、配った版そのものが更新できるか確かめる
- 依存の脆弱性: `cargo audit`（verify.sh の最後でも実行。脆弱性が出たら依存を上げる。保守終了の警告は経過観察）
- デスクトップ版の画面用ビルド: `bash scripts/build-desktop-frontend.sh`
- 配布ページと更新ファイルを置く: `bash scripts/deploy-updates.sh`（Ki の Mac で。ページは `site-draft/` を `scripts/build-site.sh` が版の情報で埋めて作る。ヘッダーは `updates-site/_headers`）
- 共有フォルダ上ではビルド成果物を実行できないので、`CARGO_TARGET_DIR` は `$HOME/.hondana-target`（スクリプトが設定する）。

## 構成
- `crates/domain`: 本・所有・名寄せ・並べ替え、ストアの公式ホスト。外部依存なし。
- 本とシリーズをどう1つにまとめるかの要件と言葉は `docs/domain/shelf-grouping.md`。まとめ方を変える時は、先にこの文書の決まりを直し、その決まりのテストを書いてから実装する（文書が指すテストが無いと検査が落ちる）。
- `crates/testkit`: テスト専用の本のビルダー。
- `crates/application`: ユースケースと保存先のトレイト。外に見せる操作は窓口 `Bookshelf` だけで、中の関数と保存先は非公開（ADR-0043）。
- `crates/adapters`: 受け渡しJSONの解析、ストアとの一致の検証、保存用JSON、presenter（画面用の文言とモデル。`presenter/` に本棚・選択肢・知らせ・「？」・文言を分ける）。
- ストアごとの違いは層ごとに1つの表に置く（ADR-0045）: domain の `holding.rs`（名前と公式のホスト）、adapters の `store_profile.rs`（URL・窓・本の開き方など）、`presenter/wording.rs` の `store_words`（文言）、`desktop/program.rs` の `scripts`（ストアの窓の JS）。
- `crates/web`: デスクトップ版の画面（Leptos、CSR）。部品は `app/`（状態・「？」・帯・読み込み・設定・本棚・道具の列・選択肢・シリーズ・カード）に分ける。本棚は `hondana-storage` が作った `Bookshelf` を受け取って使う。`desktop_bridge.rs` が Tauri を呼ぶ。
- `crates/storage`: 端末内保存（localStorage）。保存先の型は非公開で、`open_bookshelf()` だけを出す。
- `crates/desktop`: Tauri の殻。コマンドは `build.rs` の AppManifest で宣言したものだけで、 `main` の窓にだけ許す。ストアの窓に常駐のスクリプトを入れない。ファイル操作・通信・シェルのプラグインは入れない（いずれも検出）。 `windows.rs`（窓の土台）→ `login.rs` → `store_pages.rs` → `shelf_reading.rs`（一覧を読む）・`book_opening.rs`（本を開く）の順に積む。`updates.rs` は更新、`checking.rs` は開発版だけの切り替え。
- `crates/adapters/src/desktop.rs`: 結果の読み取り（`read_probe`）。ストアの窓で動かす JS の組み立ては `desktop/program.rs`。`examples/write_collectors.rs` が同じ JS を書き出し、`e2e/collector.test.ts` が jsdom で実行して確かめる。
- `store-scripts/`: デスクトップ版のストアの窓で動く小さな TypeScript（Node のテスト付き）。`shared/` が共通（`desktop.ts` が結果を置く部分、`page.ts` がブラウザとの境目、`open-book.ts` が本の開き方）、`stores/<ストア>/` がストアごとの読み方（`shelf.ts`）と開き方（`reader.ts`）、`entry/` が入口と全ストアをまとめたテスト。ストアどうしは参照しない。`built/` は `bash scripts/docker.sh bash scripts/build-store-scripts.sh` で作る JS で、手で直さずコミットする（ずれると検査が落ちる）。
- `e2e/`: ビルドした画面を jsdom で動かす画面テスト（TypeScript）。実時間を待たず、`fake-clock.ts` の時計を進める。操作は `harness.ts`、まねた窓は `fake-window.ts`、まねたストアのページは `store-page.ts`、ストアの答えは `store-replies.ts` の1か所（`fake-stores.ts` が本物のアプリにも同じ答えを返す）。
