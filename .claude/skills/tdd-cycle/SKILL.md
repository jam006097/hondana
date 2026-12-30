---
name: tdd-cycle
description: まとめ本棚で機能を足す・直すときの t-wada流TDDの手順。コードを書く前に必ず使う。
---

# TDDサイクル

1. `docs/test-list.md` の該当箇所にテストを書き出す。思いついたものは末尾に足す。
2. 1つ選ぶ。テストは `crates/<層>/tests/` に公開APIだけを使って書く（UIの見た目に関わるものは `e2e/`、ブックマークレットは `bookmarklet/*.test.cjs`）。
3. 実行して**落ちること**を確かめる（赤）。落ちないテストは信用しない。出力に `FAILED` かコンパイルエラーが出たのを目で見てから次へ進む（出力を絞り込んで何も出なかった時は、赤ではなく「確かめていない」）。
4. 通す最小の実装を書く（緑）。
5. 重複・名前・型を整える（リファクタリング）。不正な値が入り得るなら newtype にする。
6. `docs/test-list.md` のその行を `[x]` にする。
7. `bash scripts/verify.sh` が「すべて緑」になるまで次へ進まない。
8. 1機能が終わったら `feature-review` スキルへ。

置き場所の判断:
- 本・名寄せ・並べ替えなどのルール → domain
- 取り込む・見る・消すの流れ → application
- 外から来るJSONの解析、画面の文言やリンクの組み立て → adapters（presenter）
- 画面の結線だけ → web（ここにロジックを書くと check-constraints が止める）
