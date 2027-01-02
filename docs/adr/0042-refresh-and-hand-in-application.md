# ADR-0042: 「一覧を更新」の進め方と、手直しの保存を application に置く

## 状態
採用（2027-01-02）

## 背景
- Ki「本棚まとめのアーキテクチャ構造を確認して。クリーンアーキテクチャとなっているか、uiと分離できているか確認して」。確かめた結果、次の2つが web（画面）側に残っていた。Ki「進めて」で、次の版で中心側へ移す。動きは変えない。
  1. `crates/web/src/app/state.rs` の `refresh_all`・`reread_all`・`reread`・`replace_books` に、「一覧を更新」の進め方（どのストアを読むか、1つ失敗しても続ける、途中で本棚が空になったらやめる、読めない時は本を残す）があった。0冊なら本を残す判断が、application の `read_store_list` と別の場所にあった。
  2. シリーズの手直しの保存は、web が `BrowserRepository::change_hand` を直接呼んでいた。application にユースケースも保存の窓口（trait）も無かった。本棚を空にする時の「本と手直しを両方消す」も web にあった。

## 決定
1. 「一覧を更新」（`crates/application/src/refresh.rs`）
   - `plan_refresh`: 読むストア・確かめ中のストア・外すストアを決める（元の `Refresh::plan`）。ログインの状態は、application では `Login`（ログイン済み・分からない・未ログイン）の3つだけを受け取る。
   - `refresh_store`: 1つのストアの返事を受け取り、返事が無い→失敗、本棚が空になっていた→やめる、読めない・0冊→本を残す、形が違う→失敗、本がある→入れ替えて増減と新しい本を返す、を決める。0冊で本を残す判断は `read_store_list`（ストアごとの読み込み）と同じ application の中に並ぶ。
   - `RefreshReport`: 各ストアの結果を順に集め、本棚が空になったら止める。文章にするのは今までどおり presenter の `Refresh::report`。
   - web に残るのは、ストアへの問い合わせ（非同期）、返事の読み取り（adapters）、知らせと再描画だけ。
2. シリーズの手直し（`crates/application/src/hand.rs`）
   - 保存の窓口 `HandRepository`（`load_hand`・`save_hand`）を置き、`BrowserRepository` が実装する。
   - ユースケース: `change_hand`（本棚全体を見て直し、保存）、`forget_hand`（全部元に戻す）、`clear_shelf`（本と手直しを両方消す）、`view_groups_with_hand`（保存した手直しでまとめて見る）、`has_hand_changes`。
3. application の中を `repository`・`shelf`・`refresh`・`hand` に分け、層の決まり（`scripts/layer-rules.ts`）に書く。
4. 同じ漏れが戻らないように、`scripts/check-constraints.sh` で、web（`device_storage.rs` を除く）から保存の窓口（`.save(`・`.save_hand(`・`load_hand`）や部品（`import_holdings`・`preview_import`・`clear_library`・`view_groups_by_hand`）を直接使うと止める。自己テストで、わざと書くと落ちることを確かめる。

## LoginState を移さなかった理由
- `LoginState` は、デスクトップからの知らせ（`LoginNews`）で状態が変わる仕組みと、画面の文言（「確認中…」など）と、画面の印（`data-login`）を持つ。どれもデスクトップと画面に結びつくので adapters に残す。
- 「一覧を更新」で要るのは「読んでよいか」の3つの区分だけなので、application には `Login` を置き、`LoginState::login` で区分に直して渡す。「断られた」を未ログインとして扱うなどの区分けは、この1か所（テストあり）にある。

## 残したこと
- ストアごとの読み込みで「読み込み中に本棚を空にしたら入れない」を決める数え方（`cleared` の数）は web にある。「一覧を更新」は「本棚が空か」で決めていて、仕組みが違う。そろえると、空にしてすぐ読み込み直した時などの動きが変わるので、今回は移さず報告だけにする。
- 新しく入った本の列の並べ方（`welcome`）と、起動時にどのストアを先に開くか（`visit_stores`）は web にある。前者はこの起動の間だけの表示の状態、後者はデスクトップの窓の都合で、本棚の決まりではないので残す。

## 守り方
- `crates/application/tests/refresh.rs`・`crates/application/tests/hand.rs`（先に書き、移す前は赤）。
- 移す前に足した画面テスト: 更新中に本棚を空にした時、保存オフで更新した時（`e2e/refresh.test.ts`）。どちらも移す前の実装で通り、前者は本棚が空かの確かめを外すと落ちる。
- 今までの画面テスト（更新・手直し・空にする・保存オフ・知らせの文）は、テストを変えずに全部通る。
