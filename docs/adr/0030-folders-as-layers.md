# ADR-0030 フォルダを層にし、参照の向きを表で決めて機械で守る

- 状態: 採用（2027-01-01）。ADR-0001 を補う。
- 背景: クレートの向きは守られていたが、クレートの中は決まりが無かった。adapters の presenter と desktop が互いに参照し、desktop の `main.rs` に窓・読み込み・本を開く・更新が集まり、ストアの窓のプログラムは1つのフォルダに混ざっていた。いくつかの検査は下のフォルダを見ていなかった。Lauren Tan の「文章で頼むより、フォルダ構造・型・lint と依存グラフの検査で守る」に合わせる。
- 決定:
  - 参照してよい向きを `scripts/layer-rules.ts` の表に書く（クレート・domain と adapters と desktop と web の中のモジュール・TypeScript のフォルダ）。`scripts/layers.ts` が実際の参照を読み、表に無い参照、表に無いフォルダやモジュール、輪になった表を止める。
  - Rust の中では `crate::モジュール::名前` と書き、どこから来たかを見えるようにする。組み立ての起点（`lib.rs`・`main.rs`）だけは何でも参照してよい。
  - adapters: 共通の `store_code`・`login_news` を下に置き、desktop → presenter の一方向にする。
  - desktop: `windows`（窓の土台）→ `login` → `store_pages` → `shelf_reading`・`book_opening` の順に積む。`checking`・`updates`・`menu` は分ける。
  - ストアの窓のプログラムは `bookmarklet/` から `store-scripts/` に改め、`shared`（共通）・`stores/<ストア>`・`entry`（入口）・`built`（作った物）に分ける。ストアどうしは参照しない。
- 新しい物を足す時: 先に表へ1行足す。表を広げて逆向きを許す前に、共通の部分を下の層へ移す。
- 限り: 検査は文字の並びを読むので、マクロが作る参照は見えない。画面の部品からの `hondana_*` の参照は、クレートの向きで守る。
- 古い ADR とレビューに出てくる `bookmarklet/` は、今の `store-scripts/`。
