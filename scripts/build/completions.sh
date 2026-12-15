#!/usr/bin/env bash
# Generate shell completions for `gtmd` into <outdir>/completions.
set -euo pipefail

outdir="${1:?usage: completions.sh <outdir>}"
repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$repo"

dest="$outdir/completions"
mkdir -p "$dest"

bin=gtmd
path="target/release/$bin"
if [[ "${OS:-}" == "Windows_NT" || "$(uname -s 2>/dev/null)" == MINGW* || "$(uname -s 2>/dev/null)" == MSYS* ]]; then
  path="target/release/$bin.exe"
fi
if [[ ! -x "$path" && ! -f "$path" ]]; then
  echo "completions.sh: $path not built; run 'cargo build --release' first" >&2
  exit 1
fi
"$path" --completions bash >"$dest/$bin.bash"
"$path" --completions zsh >"$dest/_$bin"
"$path" --completions fish >"$dest/$bin.fish"
"$path" --completions elvish >"$dest/$bin.elv"
"$path" --completions powershell >"$dest/$bin.ps1"
