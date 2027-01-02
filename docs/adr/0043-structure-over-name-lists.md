# ADR-0043: 決まりは名前の一覧ではなく、構造と標準の道具で守る

## 状態
採用（2027-01-02）。ADR-0042 の追記（web が使える関数を名前で許可する）を置き換える。

## 背景
- Ki「1は置き換えましょう」「5はやはり違和感あるのでinteralなどの公開範囲で絞るべきかな。関数名で制限は良くない気がする。インターフェースに分離するなど構造や制約として対応して」。
- 1: 約60の検査が文字を探すだけの自作スクリプトで、書き方を変えるとすり抜ける。標準の道具（Clippy・cargo-deny。ESLint は前から使っている）で見られるものは移す。
- 5: `scripts/layer-rules.ts` の `WEB_MAY_USE` は関数名の許可一覧で、名前を変えればすり抜け、新しいユースケースのたびに一覧を直す必要があった。

## 決定
1. application の窓口は `Bookshelf` 1つ（`crates/application/src/bookshelf.rs`）
   - 画面に見せる操作（見る・読み込む・更新する・開いた本を覚える・手直し・空にする・保存のスイッチ・選び方を覚える）は `Bookshelf` のメソッドだけ。
   - 保存先は `Bookshelf` の中に非公開で持つ（`Box<dyn ShelfStorage>`）。ユースケースの関数と部品は `pub(crate)`。web から呼ぶとコンパイルが通らない。
   - 保存先のトレイト（`ShelfStorage`・`LibraryRepository`・`HandRepository`）は、実装するために公開のまま。web はトレイトを実装した物を持たないので、呼ぶ相手が無い。
2. 端末への保存は部品 `hondana-storage`（`crates/storage`）に置く
   - 保存先の型 `BrowserRepository` は非公開。外に出すのは `open_bookshelf()` だけで、web は出来上がった `Bookshelf` を受け取る。
   - web から localStorage などに触れるのは `crates/web/clippy.toml` で止める。web-sys を直接使える自分の部品は web と storage だけ（`deny.toml`）。
3. 標準の道具へ移した検査（10個）
   - cargo-deny（`deny.toml`）: 通信・解析のクレート、公式アプリのデータを読むクレート、危ない Tauri プラグイン。自分の部品から直接使うと止まる。ほかのクレート経由は `wrappers` で許す（Tauri が更新のために使う reqwest など）。
   - Clippy（`crates/web/clippy.toml` と `clippy.toml`）: web の `format!`・並べ替え・`normalize_text`・`enumerate`、web からの通信・ほかの窓への送信。web と desktop の日本語は `non_ascii_literal`（`main.rs` の属性）。画面の部品（`view!`）の中に書いても止まる。
   - ESLint（`eslint.config.ts`）: ストアの窓のプログラムの、外部コードの読み込み・外への通信・Cookie と保存領域・`postMessage` の送り先 `*`。
   - Clippy は近い方の `clippy.toml` だけを読むので、`crates/web/clippy.toml` に `clippy.toml` の行を全部書く（`scripts/limits.sh` が確かめる）。
4. 自己テストは道具を実際に動かす
   - `scripts/check-constraints-selftest.sh` が違反を埋めた写しで Clippy とコンパイラを動かし、埋めた場所で止まるのを確かめる（web から application の中の部品・`Bookshelf` の保存先・端末の保存先の型を使うとコンパイルエラー）。

## 手書きのまま残す検査と理由
- コメント禁止・`#[allow]`/`#[expect]` 禁止: `#[expect]` を止める lint が無い。
- 秘密の語（password など）、鍵のファイル、capabilities・tauri.conf.json・GitHub Actions・スクリプトの中身: 設定ファイルや文の決まりで、標準の道具が無い。
- domain・application・testkit の依存の向き: cargo-deny には「この部品はこれにだけ依存できる」の書き方が無い（層の向きはクレートの依存でコンパイルも止める）。
- web から Tauri を呼ぶのは `desktop_bridge.rs` だけ、環境変数は `checking.rs` だけ: 1つのファイルだけを許す書き方が Clippy に無い（`#[allow]` は禁止）。同じ手で部品に分けることはできるが、今回は見送った。

## 結果
- 関数名の一覧（`WEB_MAY_USE`）と、web の `.save(` を探す検査は消した。
- 構造で防げずに残る漏れ: web が許可された窓口を組み合わせて業務の手順を作ること。`quality-gate` スキルの4の問いで読んで確かめる。
- 開発環境の道具に cargo-deny が増えた（`docker/Dockerfile`）。
