#!/usr/bin/env bash
set -euo pipefail

outdir="${1:-.}"
mkdir -p "$outdir/man"

script_dir="$(cd "$(dirname "$0")" && pwd)"
repo_root="$script_dir/../.."
docs_dir="$repo_root/docs/man"

if ! command -v pandoc &>/dev/null; then
  echo "Error: pandoc is not installed." >&2
  exit 1
fi

for src in "$docs_dir"/*.1.md; do
  [[ -e "$src" ]] || continue
  name="$(basename "$src" .1.md)"
  target="$outdir/man/$name.1"
  if [[ ! -f "$target" ]] || [[ "$src" -nt "$target" ]]; then
    echo "Generating manpage: $name.1"
    pandoc -s -t man "$src" -o "$target"
  else
    echo "Manpage up to date: $name.1"
  fi
done

echo "Manpages generated in $outdir/man/"
ls -1 "$outdir/man/"*.1
