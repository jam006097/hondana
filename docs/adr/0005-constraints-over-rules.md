# ADR-0005 文章のルールより仕組みで制約する

- 状態: 採用（2026-12-30）
- 背景: Ki の指定は t-wada流TDD と Lauren Tan流の「制約ガチガチ」。AIが同じ誤りを繰り返さないことが目的。
- 決定: 優先順位は 型・データ構造 → コンパイラ・clippy → `scripts/check-constraints.sh` → テスト → CLAUDE.md・skills の文章。失敗や指摘は必ず上位の仕組みで再発を防ぐ。コメントは禁止。
- 記録: どの失敗をどの仕組みで防いだかは `docs/failure-guards.md`。
