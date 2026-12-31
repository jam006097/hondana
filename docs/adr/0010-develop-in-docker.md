# ADR-0010 Mac での開発は、クラウドに合わせた Docker の中で行う

- 状態: 採用（2026-12-31）
- 背景: 開発はクラウド（Ubuntu 24.04）中心で、スクリプトも Linux の書き方になっている。Mac で `verify.sh` を流すと `cp --parents` などで止まり、起動確認と cargo-audit も飛ばされた。Ki が「開発環境をクラウドに合わせ、hondana の開発は Docker の中で行う」と決めた。
- 決定:
  - `docker/Dockerfile` を開発環境の定義にする。[クラウドの公式の仕様](https://code.claude.com/docs/en/cloud-environments#installed-tools)に合わせて Ubuntu 24.04・root・Node 22・stable の Rust とし、Tauri の Linux 用ライブラリ、仮想ディスプレイ、trunk、cargo-audit を足す。
  - Mac では Colima（無料）で Docker を動かし、`scripts/docker.sh` からコマンドを実行する。ビルド結果と依存の控えは Docker のボリューム `hondana-home` に置き、Mac 側の `~/.hondana-target` と混ざらないようにする。
  - Mac に残すもの: デスクトップ版の起動、署名と版作り、公開、push。macOS の WebKit・署名の鍵・ログインが要るため。
- 守り方: `scripts/verify.sh` とコミット前フックは、Mac で実行されると自分で Docker に入り直す。Docker の仮想マシンには hondana のフォルダだけをつなぐので、署名の秘密鍵（`~/.tauri`）は中から見えない。
- 違いとリスク: クラウドは x86_64、Mac の Docker は速さのため arm64 で動かす。CPU の種類による差は見つけられない。クラウドのイメージそのものは配布されていないので、細かい版は違うことがある。
