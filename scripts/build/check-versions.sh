#!/usr/bin/env bash
# Ensure gtmd declares a versioned gtm-core dependency (required for crates.io publish).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

VERSION="$(grep -m1 '^version = ' Cargo.toml | sed 's/^version = "\(.*\)"/\1/')"
core_reqs="$(sed -n 's/^gtm-core = { version = "\([^"]*\)".*/\1/p' Cargo.toml)"

if [ -z "$core_reqs" ]; then
  echo "Error: Cargo.toml has no versioned gtm-core dependency (path-only deps cannot be published)." >&2
  exit 1
fi

while IFS= read -r core_req; do
  [ -z "$core_req" ] && continue
  echo "gtmd ${VERSION} depends on gtm-core ${core_req}"
done <<EOF
$core_reqs
EOF
