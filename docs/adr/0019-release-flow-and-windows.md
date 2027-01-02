# ADR-0019 版作りはタグから Mac で行い、Windows でもビルドできるようにする

- 状態: 採用（2026-12-31）
- 背景: Ki「全部進めて」（公開の準備: 配布ページとプライバシーポリシーの下書き、ライセンスの整理、配布の自動化、Windows 版の準備）。有料か無料かは、ストアへの問い合わせの返事を待って決める。
- 決定:
  - 版を作るのは Ki の Mac の `scripts/release-desktop.sh`。`tauri.conf.json` の version と同じ `v<版>` のタグが今のコミットにある時だけ動き、更新ファイル（署名つき）・dmg・SHA256SUMS・latest.json を作る。事前確認は `scripts/release-desktop-selftest.sh` で verify ごとに確かめる。
  - GitHub Actions では版を作らない。更新の署名の秘密鍵を Ki の Mac の外に出さない決まり（CLAUDE.md）と、ワークフローで秘密情報を使わない決まり（ADR-0002）を守るため。（Mac のランナーの費用の理由は、公開リポジトリでは無料のため ADR-0039 で外した。版を作らない決まりは変わらない）
  - Apple の署名と公証は後から足せる。`APPLE_SIGNING_IDENTITY`（と公証用の `APPLE_API_KEY` など）を Mac で設定すれば、Tauri が版作りの中で署名する。Apple Developer Program（有料）に入るかは Ki が決める。
  - Windows: 設定を OS ごとに分けた（`tauri.macos.conf.json` は app と dmg、`tauri.windows.conf.json` は NSIS のインストーラー、WebView2 は必要な時だけ取得、ユーザーごとに入れる）。アイコンに `icon.ico` を足した。クラウドで Windows 向けのコンパイル確認が通った。`windows-build` ワークフローは手動で動かした時だけ、テストとインストーラーのビルドをする（配布はしない、署名の鍵は使わない）。
  - Apple の証明書がない間も、その場の署名（`signingIdentity: "-"`）でアプリ全体に署名する。無いと、ほかの Mac で「壊れている」と出て開けない。版を作るたびに、署名と、この Mac のユーザー名が中に残っていないことを確かめる。
- 未決: Windows 版の配布と自動更新（更新ファイルの置き方と、Windows 用の latest.json）。配布すると決めた時に足す。
