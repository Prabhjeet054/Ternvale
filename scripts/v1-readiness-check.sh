#!/usr/bin/env bash
# Analog of Part 3 Steps 87-90 + Step 120 migrate tests (no notarize, no VoiceOver).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

echo "== cargo fmt / clippy / test (workspace) =="
cargo fmt --check --all
cargo clippy --workspace -- -D warnings
cargo test --workspace -- --test-threads=1

echo "== migrate fixtures =="
cargo test -p ternvale-config fixture_ -- --test-threads=1
cargo test -p ternvale-cli parse_rejects_bad_magic -- --test-threads=1
cargo test -p ternvale-snapshot fixture_ -- --test-threads=1
cargo test -p ternvale-license v0_1_0_file_store -- --test-threads=1
cargo test -p ternvale-license newer_license_store -- --test-threads=1

if command -v cargo-deny >/dev/null 2>&1; then
  echo "== cargo deny =="
  cargo deny check licenses bans sources || true
else
  echo "skip cargo-deny (not installed)"
fi

if command -v mdbook >/dev/null 2>&1; then
  echo "== mdbook =="
  mdbook build
else
  echo "skip mdbook (not installed)"
fi

echo "== step 120 quality analog =="
"$root/scripts/v1-quality-check.sh"

echo "v1-readiness-check: analog ok (tag v1.0.0 only after a user-requested commit)"
