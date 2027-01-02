# ADR 一覧

| 番号 | 決定 |
| --- | --- |
| [0001](0001-clean-architecture.md) | クリーンアーキテクチャと4つのクレート、UIとロジックの分離 |
| [0002](0002-no-server-no-secrets.md) | サーバーを持たず、ログイン情報も個人情報も扱わない |
| [0003](0003-bookmarklet-viewer-import.md) | ブックマークレットで自分の本棚を自分のブラウザに渡す（0018で置き換え） |
| [0004](0004-device-storage-opt-in.md) | 端末内保存はオプトインで localStorage（0018で置き換え） |
| [0005](0005-constraints-over-rules.md) | 文章のルールより仕組みで制約する |
| [0006](0006-desktop-local-libraries.md) | （置き換え済み）デスクトップ版は公式アプリの手元データを読む |
| [0007](0007-desktop-login-windows.md) | デスクトップ版は、アプリ内のログイン窓で開いた公式の本棚ページから読む |
| [0008](0008-desktop-keep-login-and-shelf.md) | デスクトップ版は、ログイン状態と本棚の一覧をこのパソコンに残す |
| [0009](0009-automatic-security-updates.md) | セキュリティの更新は Dependabot と週1回の cargo-audit で自動で届け、デスクトップ版は署名つきの自動更新にする |
| [0010](0010-develop-in-docker.md) | Mac での開発は、クラウドに合わせた Docker の中で行う |
| [0011](0011-open-the-reader-not-the-shop.md) | 本のボタンは購入ページではなく、読む場所を開く（Kindle の開き方は 0015 で置き換え） |
| [0012](0012-name-and-look.md) | アプリ名は「電子書籍まとめ本棚」、見た目はシンプルにし、迷う所に「？」を置く |
| [0013](0013-oss-licenses.md) | 依存のライセンスは許容型だけにし、全文を「ライセンス」ページで表示する |
| [0014](0014-recent-first.md) | 本棚は「最近開いた順」で始める |
| [0015](0015-quick-open-and-quiet-check.md) | 本はすぐ開き、新しく買った本は聞いてから反映する（デスクトップ版。確認の部分は0021で置き換え） |
| [0016](0016-honto.md) | hontoを3つ目のストアとして足す（実物の確認待ち） |
| [0017](0017-speed.md) | 速さを測り、遅くなったら検査で止める |
| [0018](0018-desktop-only.md) | Web版をやめてデスクトップ版だけにする |
| [0019](0019-release-flow-and-windows.md) | 版作りはタグから Mac で行い、Windows でもビルドできるようにする |
| [0020](0020-reader-recency-samples.md) | どのストアの本も読む窓で開き、読んだ順に並べ、サンプルは隠す |
| [0021](0021-refresh-button.md) | 本棚の自動確認をやめ、「一覧を更新」ボタンにする |
| [0022](0022-proprietary-license.md) | 自分のコードは非公開・全権利保有にする（0025で置き換え） |
| [0023](0023-first-release-mac-unregistered.md) | 最初の配布は Mac 版だけ、Apple の開発者登録なしで出す |
| [0024](0024-publish-site-and-mac-app.md) | 配布ページと Mac 版を Cloudflare Pages に出す |
| [0025](0025-gpl.md) | 自分のコードを GPL-3.0-or-later にして、OSS として出す準備をする |
| [0026](0026-typescript-and-limits.md) | JavaScript をやめて TypeScript にし、桁・行数・複雑さ・カバレッジの上限を検査する |
| [0027](0027-login-state-and-notices.md) | ストアごとのログイン状態を出し、知らせを画面の下に浮かべる |
| [0028](0028-prove-before-release.md) | 機能とテストをセットにし、本物で確かめた版だけを出す |
| [0029](0029-no-personal-information.md) | アプリもプロジェクトも、人の個人情報を持たない |
| [0030](0030-folders-as-layers.md) | フォルダを層にし、参照の向きを表で決めて機械で守る |
| [0031](0031-tests-without-screen-or-login.md) | 本物のアプリを、画面もログインも使わずに毎回確かめる |
| [0032](0032-keyboard-and-spoken-names.md) | キーボードで本を選び、読み上げで本を区別できるようにする |
| [0033](0033-remember-view-choices.md) | 選んだまとめ方・並べ方を、保存がオンの時だけ覚える |
| [0034](0034-refresh-reads-signed-in-stores.md) | 「一覧を更新」は、ログイン済みのストアを本棚に本が無くても読み、1つで止まらない |
| [0035](0035-show-arrivals.md) | 新しく入った本を、本棚の上にこの起動のあいだだけ見せる |
| [0036](0036-next-volume.md) | シリーズの札から、最後に開いた巻の次をすぐ開く |
| [0037](0037-hand-grouping.md) | シリーズのまとめ方を手で直す |
| [0038](0038-keep-books-on-doubtful-reads.md) | 疑わしい読み込みで本を消さない・壊れた保存を取っておく |
| [0039](0039-ci-on-github.md) | GitHub でプッシュと PR ごとに全部の検査を回す（公開は自動にしない） |
| [0040](0040-find-and-gather.md) | 探し方を広げ、1冊ずつの本から新しいシリーズを作り、抜けのあるシリーズだけを出す |
| [0041](0041-calmer-screen-and-paper-look.md) | 画面を本が主役の並びに整え、紙の本棚のような見た目にする |
| [0042](0042-refresh-and-hand-in-application.md) | 「一覧を更新」の進め方と、手直しの保存を application に置く |
| [0043](0043-structure-over-name-lists.md) | 決まりは名前の一覧ではなく、構造と標準の道具で守る |
| [0044](0044-open-after-login.md) | 本を開く時にログインが切れていたら案内し、ログイン後にその本を開く |
| [0045](0045-one-profile-per-store.md) | ストアごとの違いは、層ごとに1つの表にまとめる |

新しいADRは `.claude/skills/adr` の手順で足す。
