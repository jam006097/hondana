#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
hook=.git/hooks/pre-commit
cat > "$hook" <<'HOOK'
#!/usr/bin/env bash
set -euo pipefail
[ "$(uname -s)" != "Darwin" ] || exec bash scripts/docker.sh bash .git/hooks/pre-commit
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.hondana-target}"
cargo fmt --all --check
bash scripts/check-constraints.sh
cargo clippy --workspace --all-targets --quiet -- -D warnings
cargo test --workspace --quiet > /dev/null
HOOK
chmod +x "$hook"
echo "pre-commit フックを入れました（fmt・制約・clippy・テストが通らないとコミットできません）"
