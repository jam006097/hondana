# ADR-0039: GitHub でプッシュと PR ごとに全部の検査を回す（公開は自動にしない）

## 状態
採用（2027-01-02）。ADR-0009 の「Actions で全テストを回さない」と、ADR-0019 の「Mac のランナーは無料枠の消費が大きい」を置き換える。ADR-0019 の「Actions では版を作らない・署名の秘密鍵を Mac の外に出さない」はそのまま。

## 背景
- Ki「githubと連携したciCDを整備して」「操作はMacに依頼して」「先にクラウドでできることを進めてて」。
- ADR-0009 は無料枠を守るため全テストを Actions で回さないと決めた。今はリポジトリが公開で、GitHub の公式の説明では、公開リポジトリの標準のランナー（Linux・Windows・macOS の arm64 を含む）は無料で、使える時間の上限も無い（[GitHub Actions billing](https://docs.github.com/en/billing/concepts/product-billing/github-actions)、[GitHub-hosted runners reference](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)、2027-01-02 に確認）。大きいランナーは有料なので使わない。

## 決定
- `.github/workflows/ci.yml` を、どのブランチへのプッシュでも、PR でも、手動でも動かす。
  - `verify`（ubuntu-24.04）: `docker/Dockerfile` の開発用の環境を作り（GitHub のキャッシュに残す）、その中で `HONDANA_CI=1 bash scripts/verify.sh` を流す。中身は手元と同じ（書式・制約・長さ・型・シェル・自己テスト・clippy・全テスト・網羅率・画面テスト・にせのストアでの本物のアプリ・速さ・ライセンス・脆弱性）。
  - 本物のストアでの確認（`scripts/live-check.sh`）は、Ki のログインが要るので CI の対象外。`HONDANA_CI=1` の時だけ、verify.sh は最後の実物確認の記録の不足を知らせるだけにして緑で終わる。公開の前の決まり（`release-desktop.sh` が実物確認の記録を求める）は変えない。
  - `mac`（macos-15、Apple silicon）: 画面を作り、デスクトップ版のテストを流し、署名なしで app と dmg を作り、`scripts/mac-bundle-check.sh` で版の番号・Apple silicon 用・ビルドした人の名前が入っていない・dmg が壊れていないことを確かめる。
  - Mac の窓・メニュー・Dock の確認（`scripts/shell-check.sh`）は、本物のストアと配布サイトをログインなしで開くので、手動で選んだ時（`mac_shell`）だけ流す。
- 守り（check-constraints が止める。自己テストで、破ると落ちることを確かめる）: 外部の部品はコミットの値（40桁）で固定する。`pull_request_target` と `workflow_run` を使わない（外部からの PR で書き込みや秘密に届かない）。書き込みの権限を渡さない。checkout は `persist-credentials: false`。これまでどおり `permissions`・`timeout-minutes` を書き、`secrets.` を使わない。
- 公開（CD）は自動にしない。版を作って署名し、Cloudflare に置くのは、今までどおり Ki の確認のあとに Mac で行う。署名の鍵と Cloudflare のトークンは GitHub に置かない。
- Dependabot が TypeScript の大きな版上げを出さないようにする（検査の道具がまだ対応しておらず、入れるとインストールが止まるため）。

## 守り方
- `scripts/check-constraints.sh` のワークフローの決まりと、その自己テスト（`scripts/check-constraints-selftest.sh`）。
- GitHub 上で `ci` が緑になるのを確かめてから取り込む。

## 結果・リスク
- プッシュごとに GitHub 上で全部の検査が回るので、Claude のクラウドと Mac で毎回流さなくてよくなる。
- macOS のランナーは混んでいると始まるのが遅れる（2027-01-02 に1回、割り当てられずに取り消された）。
- CI の Mac のビルドは、公開の手順と同じく、ビルドした場所のパスを消す設定で作る（無いと配布物の確認で落ちる）。
- ライセンスの一覧は、ライセンスのファイルを複数持つ依存（miniz_oxide）で、環境によって選ばれるファイルが変わった。about.toml でファイルを指定し、どの環境でも同じ一覧になるようにした。
- 公開を自動にする案（署名の鍵と Cloudflare のトークンを GitHub に置く）は採らない。利点と危険は、2027-01-02 の報告で Ki に示した。
