# ADR-0004 端末内保存はオプトインで localStorage

- 状態: ADR-0018 で置き換え（2026-12-31）。以前は採用（2026-12-30）。企画書では IndexedDB としていたが変更。
- 背景: 「情報を保存しない」方針と、毎回取り込み直す手間の両立。
- 決定: 初期値は保存しない（タブを閉じると消える）。利用者がチェックを入れた時だけ、その端末の localStorage に保存する。数千冊でも数MBに収まるので同期APIで足りる。オフにすると保存データを消す。
- 守り方: localStorage に触れてよいのは部品 `hondana-storage`（`crates/storage`）だけ。web からは Clippy が止め、web-sys を直接使える部品は cargo-deny で web と storage に限る（ADR-0043）。読み込み時はドメインの検証を通し直す。
