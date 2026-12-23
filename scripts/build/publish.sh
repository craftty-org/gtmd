#!/usr/bin/env bash
# Publish gtmd to crates.io.
#
# gtmd depends on gtm-core (git dependency). For crates.io publishing of gtmd,
# ensure gtm-core is published/available as required by the release process.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

VERSION="$(grep -m1 '^version = ' Cargo.toml | sed 's/^version = "\(.*\)"/\1/')"
CRATE="gtmd"

DRY_RUN=""
for arg in "$@"; do
  case "$arg" in
    --dry-run) DRY_RUN="--dry-run" ;;
    *) echo "Error: unknown argument '$arg'. Usage: $0 [--dry-run]" >&2; exit 1 ;;
  esac
done

echo "Publishing ${CRATE} v${VERSION}..."

if [ -n "${DRY_RUN}" ]; then
  echo "Dry run — verifying packaging, no uploads."
fi

published=0
allow_dirty=""
for attempt in 1 2 3 4 5 6; do
  set +e
  out="$(cargo publish ${DRY_RUN} ${allow_dirty} -p "${CRATE}" 2>&1)"
  status=$?
  set -e
  if [ "${status}" -eq 0 ]; then
    echo "   ✓ ${CRATE} published (v${VERSION})"
    published=1
    break
  fi
  if grep -q "already exists" <<<"${out}"; then
    if [ -n "${DRY_RUN}" ]; then
      echo "   ✓ ${CRATE} v${VERSION} packages (version already on crates.io)"
    else
      echo "   ✓ ${CRATE} v${VERSION} already published, skipping"
    fi
    published=1
    break
  fi
  # Resolver may refresh Cargo.lock during publish verification (e.g. a
  # constrained build-dep like vergen). Retry once allowing the dirty lockfile.
  if [ -z "${allow_dirty}" ] && grep -q "Cargo.lock" <<<"${out}" && grep -q "not yet committed" <<<"${out}"; then
    echo "   · ${CRATE}: publish dirtied Cargo.lock during packaging; retrying with --allow-dirty"
    allow_dirty="--allow-dirty"
    continue
  fi
  if grep -Eq "failed to select a version for the requirement|no matching package named|failed to prepare local package for uploading" <<<"${out}"; then
    echo "   · ${CRATE}: index propagation pending; retrying in 30 s (${attempt}/6)..."
    sleep 30
    continue
  fi
  echo "${out}" >&2
  exit 1
done
if [ "${published}" -ne 1 ]; then
  echo "${CRATE} v${VERSION}: not published after 6 attempts" >&2
  exit 1
fi
