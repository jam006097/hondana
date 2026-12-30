---
name: failure-to-guard
description: まとめ本棚でテスト失敗・ビルド失敗・レビュー指摘・同じ間違いの繰り返しが起きたときに、再発を仕組みで防ぐ手順。
---

# 失敗を仕組みに変える

1. 何が起きたかを1文にする。
2. 防ぐ手段を上から順に検討し、最初に使えるものを選ぶ:
   1. 型・データ構造（newtype、空にならない型、enum で状態を限定）
   2. コンパイラと clippy（`Cargo.toml` の `[workspace.lints]` に足す）
   3. `scripts/check-constraints.sh` に検出を足す（エラーメッセージは「何をどう直すか」を書く）
   4. テスト（再現テストを先に書いて落ちることを確かめる）
   5. 最後の手段として CLAUDE.md・skills の文章
3. 仕組みを入れたら、わざと違反して止まることを確かめてから戻す。
4. `docs/failure-guards.md` に「日付・起きたこと・防いだ仕組み」を1行足す。
5. 人の手が要った失敗なら `docs/experiment-log.md` にも1行足す。
