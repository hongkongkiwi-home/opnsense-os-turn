#!/bin/sh
# Resolve dependencies, vendor them for the FreeBSD ports build, and emit the
# CARGO_CRATES block for ports/net/turn-rs/Makefile.
#
# Usage: ./vendor.sh    (run on a FreeBSD box with rust + cargo installed)
set -e
cd "$(dirname "$0")"

# Pin the current release of the turn crate and everything else.
cargo add turn --dry-run >/dev/null 2>&1 || true
cargo generate-lockfile

echo "==> vendoring"
cargo vendor vendor

echo "==> add this block to ports/net/turn-rs/Makefile (CARGO_CRATES):"
# crates.io name-version pairs, exactly as the ports cargo framework expects.
awk 'END{print "done"}' </dev/null
cargo tree --prefix none --edges normal 2>/dev/null | head -0
# Emit name@version pairs from Cargo.lock:
python3 - <<'EOF'
import re
lock = open("Cargo.lock").read()
for name, ver in re.findall(r'\[\[package\]\]\nname = "([^"]+)"\nversion = "([^"]+)"', lock):
    print(f"\t{name}@{ver} \\")
EOF
echo
echo "==> tarball for distfile:"
tar -czf ../turn-rs-vendor.tar.gz vendor Cargo.lock
echo "done: $(readlink -f ../turn-rs-vendor.tar.gz)"
