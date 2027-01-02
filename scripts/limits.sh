#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
failed=0
most_branches=7
pinned() {
  grep -qxF -- "$2" "$1" || { echo "制約違反: $3（$1 の「$2」を変えない）"; failed=1; }
}
pinned rustfmt.toml 'max_width = 80' "1行は80桁まで。rustfmt の max_width は 80"
pinned clippy.toml 'too-many-lines-threshold = 24' "1つの関数は24行まで"
pinned eslint.config.ts 'const LONGEST_FUNCTION = 24;' "1つの関数は24行まで"
pinned eslint.config.ts 'const MOST_BRANCHES = 7;' "複雑さは7まで"
pinned scripts/check-width.ts 'const WIDEST_LINE = 80;' "1行は80桁まで"
pinned scripts/limits.sh 'most_branches=7' "複雑さは7まで"
pinned scripts/coverage.sh 'least=90' "カバレッジは90%以上"
loosened=$(git grep --untracked -nE 'too_many_lines|cognitive_complexity|allow\(clippy::(all|pedantic)\)' -- '*.rs' '*Cargo.toml' || true)
[ -z "$loosened" ] || { echo "制約違反: 行数の上限を外さない"; echo "$loosened"; failed=1; }
nested=$(git ls-files -co --exclude-standard | grep -E '^crates/(.*/)?\.?(clippy|rustfmt)\.toml$' | grep -vx 'crates/web/clippy.toml' || true)
[ -z "$nested" ] || { echo "制約違反: 上限の設定を部品ごとに置かない: $nested"; failed=1; }
web_missing=$(grep -vxFf crates/web/clippy.toml clippy.toml || true)
[ -z "$web_missing" ] || { echo "制約違反: crates/web/clippy.toml にも clippy.toml の行を全部書く（Clippy は近い方の設定だけを読む）: $web_missing"; failed=1; }
node scripts/check-width.ts || failed=1
status=0
complex=$(lizard --languages rust --CCN "$most_branches" --length 1000 --arguments 100 --warnings_only crates) || status=$?
[ "$status" -eq 0 ] || { [ "$status" -eq 1 ] && [ -n "$complex" ]; } || { echo "制約違反: 複雑さを測れませんでした（bash scripts/docker.sh bash scripts/limits.sh で動かす）"; failed=1; }
[ -z "$complex" ] || { echo "制約違反: 複雑さ（循環的複雑度）は7まで"; echo "$complex"; failed=1; }
exit "$failed"
