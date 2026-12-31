#!/usr/bin/env bash
# Type-check menew-core (and its tests) for Windows from a Linux machine, with clippy, before the
# `core-windows` CI job does it for real. menew-core is shared with Menew for Windows (Quost/menew-windows).
#
#   rustup target add x86_64-pc-windows-gnu   # once
#   scripts/check-core-windows.sh
#
# Needs clang. Nothing is linked and no test runs: the bundled SQLite would need a MinGW toolchain, so a stub
# compiler hands its build script empty objects (cargo check never links). Only the CI job runs the tests.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v clang >/dev/null || { echo "clang is needed" >&2; exit 1; }
rustup target list --installed | grep -qx x86_64-pc-windows-gnu || {
    echo "run: rustup target add x86_64-pc-windows-gnu" >&2
    exit 1
}

stub="$(mktemp -d)"
trap 'rm -rf "$stub"' EXIT
cat >"$stub/cc" <<'EOF'
#!/bin/sh
# compiler detection: answer like clang; compiling: an empty COFF object at the requested output
case " $* " in *" -E "*) exec clang "$@";; esac
out=""; prev=""
for a in "$@"; do
    [ "$prev" = "-o" ] && out="$a"
    case "$a" in -Fo*) out="${a#-Fo}";; esac
    prev="$a"
done
[ -n "$out" ] && exec clang -target x86_64-pc-windows-gnu -x c -c /dev/null -o "$out"
exit 0
EOF
chmod +x "$stub/cc"

CC_x86_64_pc_windows_gnu="$stub/cc" AR_x86_64_pc_windows_gnu=ar CARGO_TARGET_DIR=target/windows-check \
    cargo clippy -p menew-core --all-targets --target x86_64-pc-windows-gnu -- -D warnings
echo "menew-core type-checks for Windows (tests not run: they run in Menew for Windows' CI)"
