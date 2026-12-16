#!/usr/bin/env bash
# Ensure gtmd declares gtm-core as a git dependency (not a crates.io crate).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

VERSION="$(grep -m1 '^version = ' Cargo.toml | sed 's/^version = "\(.*\)"/\1/')"
if grep -q '^gtm-core = { git = "https://github.com/craftty-org/gtm-core"' Cargo.toml; then
  echo "gtmd ${VERSION} depends on gtm-core (git)"
  exit 0
fi

echo "Error: Cargo.toml must depend on gtm-core via git (not crates.io)." >&2
exit 1
