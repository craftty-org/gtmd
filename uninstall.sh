#!/usr/bin/env bash
set -euo pipefail

PREFIX="${PREFIX:-$HOME/.local}"
BIN_DIR="$PREFIX/bin"

rm -f "$BIN_DIR/gtmd"
rm -f "$HOME/.config/systemd/user/gtmd.service"

echo "gtmd uninstalled from $BIN_DIR"
