# ADR-0001 クリーンアーキテクチャと4つのクレート

- 状態: 採用（2026-12-30）
- 背景: 画面を人が見なくても正しさを確かめられるよう、ロジックを画面から切り離してネイティブで速くテストしたい。
- 決定: Cargo ワークスペースを domain / application / adapters / web に分け、依存は外側から内側への一方向にする。画面用の文言・リンク・選択肢の解釈は adapters::presenter に置き、web は結線だけにする。
- 守り方: クレートの依存関係で逆向き参照はコンパイルできない。check-constraints が domain の外部依存、application の domain 以外への依存、web 内の `format!`・並べ替え・正規化を検出する。
- 結果: domain と presenter のテストは数ミリ秒で回る。web の動作は e2e（jsdom）で確かめる。
