# ADR 一覧

| 番号 | 決定 |
| --- | --- |
| [0001](0001-clean-architecture.md) | クリーンアーキテクチャと4つのクレート、UIとロジックの分離 |
| [0002](0002-no-server-no-secrets.md) | サーバーを持たず、ログイン情報も個人情報も扱わない |
| [0003](0003-bookmarklet-viewer-import.md) | ブックマークレットで自分の本棚を自分のブラウザに渡す |
| [0004](0004-device-storage-opt-in.md) | 端末内保存はオプトインで localStorage |
| [0005](0005-constraints-over-rules.md) | 文章のルールより仕組みで制約する |
| [0006](0006-desktop-local-libraries.md) | （置き換え済み）デスクトップ版は公式アプリの手元データを読む |
| [0007](0007-desktop-login-windows.md) | デスクトップ版は、アプリ内のログイン窓で開いた公式の本棚ページから読む |
| [0008](0008-desktop-keep-login-and-shelf.md) | デスクトップ版は、ログイン状態と本棚の一覧をこのパソコンに残す |
| [0009](0009-automatic-security-updates.md) | セキュリティの更新は Dependabot と週1回の cargo-audit で自動で届け、デスクトップ版は署名つきの自動更新にする |
| [0010](0010-develop-in-docker.md) | Mac での開発は、クラウドに合わせた Docker の中で行う |
| [0011](0011-open-the-reader-not-the-shop.md) | 本のボタンは購入ページではなく、読む場所を開く |

新しいADRは `.claude/skills/adr` の手順で足す。
