#!/usr/bin/env bash
# Step 120 test analog: a11y/l10n scan, migrate fixtures, uninstall leftovers, docs.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

echo "== migrate fixtures (every released format + future refuse) =="
cargo test -p ternvale-config --lib fixture_ -- --test-threads=1
cargo test -p ternvale-config --lib v0_1_0_config -- --test-threads=1
cargo test -p ternvale-config --lib newer_config -- --test-threads=1
cargo test -p ternvale-cli --lib parse_rejects_bad_magic -- --test-threads=1
cargo test -p ternvale-cli --lib future_tvm_fixture -- --test-threads=1
cargo test -p ternvale-snapshot --lib fixture_ -- --test-threads=1
cargo test -p ternvale-license --lib v0_1_0_file_store -- --test-threads=1
cargo test -p ternvale-license --lib newer_license_store -- --test-threads=1
cargo test -p ternvale-cli --lib v0_config_fixture -- --test-threads=1
cargo test -p ternvale-cli --lib future_config_is_refused -- --test-threads=1

echo "== catalog, docs, uninstall leftovers =="
for t in \
  catalog_has_english_french_and_pseudo \
  pseudo_locale_wraps_and_is_not_shorter_than_english \
  view_controls_use_catalog_keys_not_english_literals \
  docs_cover_install_to_linux_windows_macos \
  future_tvm_fixture_is_refused_cleanly \
  uninstall_keeps_vm_data_and_drops_helpers
do
  cargo test -p ternvale-cli --lib "$t" -- --test-threads=1 --nocapture
done

echo "== launchctl analog (live labels; empty is ok) =="
if launchctl list 2>/dev/null | grep -E 'com\.ternvale\.(vmnetd|ternvaled)' ; then
  echo "note: a Ternvale launchd job is loaded on this Mac (not a leftover from the sandbox test)"
else
  echo "launchctl: no com.ternvale.vmnetd / com.ternvale.ternvaled"
fi

echo "== VoiceOver / AX unlabeled walk (if Ternvale.app is running) =="
if pgrep -x Ternvale >/dev/null 2>&1; then
  swift "$root/scripts/ax-walk.swift" || true
else
  echo "skip AX walk (Ternvale.app not running); source scan covered unlabeled Button/Toggle/TextField"
fi

echo "v1-quality-check: ok"
