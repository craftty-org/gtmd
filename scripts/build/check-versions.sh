#!/usr/bin/env bash
# Ensure gtmd declares a versioned gtm dependency (required for crates.io publish).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

VERSION="$(grep -m1 '^version = ' Cargo.toml | sed 's/^version = "\(.*\)"/\1/')"
gtm_reqs="$(sed -n 's/^gtm = { version = "\([^"]*\)".*/\1/p' Cargo.toml)"

if [ -z "$gtm_reqs" ]; then
  echo "Error: Cargo.toml has no versioned gtm dependency (path-only deps cannot be published)." >&2
  exit 1
fi

while IFS= read -r gtm_req; do
  [ -z "$gtm_req" ] && continue
  echo "gtmd ${VERSION} depends on gtm ${gtm_req}"
done <<EOF
$gtm_reqs
EOF
