#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
hook=.git/hooks/pre-commit
cat > "$hook" <<'HOOK'
#!/usr/bin/env bash
exec bash "$(git rev-parse --show-toplevel)/scripts/pre-commit.sh"
HOOK
chmod +x "$hook"
echo "pre-commit フックを入れました（fmt・制約・桁と行数と複雑さ・TypeScript・clippy・テストが通らないとコミットできません）"
