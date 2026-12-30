# ADR-0009 セキュリティの更新は Dependabot と週1回の cargo-audit で自動で届ける

- 状態: 採用（2026-12-31）
- 背景: Ki が「セキュリティの更新が自動で入る仕組み」を求めた。同じ GitHub アカウントの別リポジトリで Actions の無料枠が上限に来たことがあるため、無料枠をほとんど使わない形にする。
- 決定:
  - `.github/dependabot.yml`: Rust（`Cargo.lock`）、画面テストの npm（`e2e/`）、GitHub Actions の更新を毎週月曜 6:00（日本時間）に確かめ、まとめたプルリクエストを作る。脆弱性の修正（セキュリティ更新）は Rust の分を1つにまとめる。Dependabot の実行は GitHub の Actions の無料枠を使わない（[GitHub のドキュメント](https://docs.github.com/en/code-security/concepts/supply-chain-security/dependabot-on-actions)）。
  - `.github/workflows/security-audit.yml`: 毎週月曜 6:00 と、`Cargo.lock` を変えるプルリクエストで `cargo-audit` を実行する。ビルドはせず、出来合いの `cargo-audit` で `Cargo.lock` を照合するだけなので1回1分程度。`timeout-minutes: 5` で上限を切る。権限は読むだけ。秘密情報は使わない。
  - `scripts/verify.sh` の最後で `cargo-audit` を実行する（入っていれば）。開発のたびに脆弱性を照合する。
  - 取り込み: Dependabot のプルリクエストは、Claude がクラウドで `scripts/verify.sh`（全テスト）を通してからマージする。GitHub Actions では全テストを回さない（Tauri と wasm のビルドで1回10分を超え、無料枠を圧迫するため）。
  - 届いた更新を使う: Web版は Mac から `scripts/deploy.sh` で公開し直す。デスクトップ版は作り直す（下の「未決」）。
- Ki に1回だけ頼むこと: リポジトリの Settings → Code security（Advanced Security）で「Dependabot alerts」と「Dependabot security updates」をオンにする。このセッションの GitHub の権限では設定を変えられない。オンにしなくても、週1回の版の更新と cargo-audit は動く。
- 無料枠が尽きた時: `security-audit` だけが動かなくなる（Dependabot は止まらない）。その間も `verify.sh` で照合される。
- 守り方: ワークフローに `permissions` と `timeout-minutes` がない、または `secrets.` を使うと check-constraints が止める。
- 未決（Ki が決める）: デスクトップ版のアプリ自体の自動更新。
  - A. 自動更新なし。Mac の Claude Code に「作り直して」と頼むと `git pull` と `cargo tauri build` で更新する。無料。今の方針（アプリから通信しない）のまま。
  - B. Tauri の更新機能（updater）。更新の置き場を Cloudflare Pages（無料）に置き、アプリが起動時に1か所だけ確かめる。更新に付ける署名の鍵（無料）を Ki が持つ必要があり、「アプリから通信しない」の例外を作ることになる。
  - C. B に加えて Apple の署名・公証（年額有料）。ほかの人に配るなら要る。
