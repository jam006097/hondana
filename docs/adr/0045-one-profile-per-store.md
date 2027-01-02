# ADR-0045: ストアごとの違いは、層ごとに1つの表にまとめる

## 状態
採用（2027-01-02）

## 背景
- Ki「これから、対応する店舗を増やしていく予定です。コアのロジックは共通していると思うので、インターフェースで切り替えるような多態性も備えるべきか検討して。」→「進めて」（動きを変えない整理として、次の版で）。
- 並べ替え・シリーズのまとめ・「一覧を更新」はもうストアに依らない。一覧を読む TypeScript も `StoreSpec` で切り替わっている。
- 一方、URL・ログインのページ・窓の名前・文言などの違いが、Rust の15のファイル（テスト用と確認用を含む）の `match` に散らばっていた。Kindle だけの分岐（本の開き方）が、画面（web）と表示（presenter）にもあった。

## 決定
1. `Store` の enum は残す。足し忘れをコンパイラが止める良さを保つ。
2. ストアの違いを、層ごとに1つの表へまとめる。どれも `match store` が1つだけで、ストアを足すと足し忘れをコンパイラが止める。
   - domain `holding.rs`: 名前と公式のホスト（業務ルール。今まで通り）。
   - adapters `store_profile.rs` の `StoreProfile`（C# の record にあたる値）: 窓の名前、本棚とログインのページ、読む画面の URL、リーダーのホスト、本の置き場所、以前の販売ページの形、著者の区切り、一覧の形、本の番号の形、本の開き方。
   - adapters `presenter/wording.rs` の `store_words`: 画面の文言（印の CSS、本を開いている時の文）。文言は presenter に置くので、層をまたがせない。
   - adapters `desktop/program.rs` の `scripts`: ストアの窓で動かす JS（作った JS を埋め込む。画面の WASM に入れないため、別の表にする）。
3. 本の開き方は `BookOpening` の2種類から選ぶ。`Direct`（窓で本のページを直接開く。今の Kindle）と `ThroughShelf`（本棚のページを通って開く。今の楽天Kobo・honto）。web と presenter は、ストアの名前ではなく開き方で分かれる。
4. 値を返すだけのメソッドが並ぶ大きな trait は作らない。2種類に収まらない開き方のストアが出た時に、開き方だけを trait として切り出す。

## 結果
- 1店舗足す時に直す Rust のファイルは15から7になった（`holding.rs`・`store_profile.rs`・`wording.rs`・`program.rs`・`desktop.rs` の `WAITING_READERS`・testkit・確認用の `live_check.rs`）。`WAITING_READERS` は、開き方と合っているかをテストが確かめる。`Store::ALL` は、並びを確かめるテストがある。
- 残るストア固有のもの: `Direct` で開くデスクトップのコマンドは `open_kindle_book` の名前のまま（画面とのやりとりの名前で、テストも使う）、着いたページを見る `KindleOpening` も Kindle 用。2つ目の `Direct` のストアを足す時に、名前と中身をストアを受け取る形にする。Kindle だけの一覧の形（`ListShape::Kindle`）の読み方も import に残る。
- TypeScript 側は、`store-scripts/stores/<ストア>/` と入口のファイル、にせのストアの答え、印の CSS を足す（置き場所は層の検査が止める）。
