VERSION := $(shell cargo metadata --no-deps --format-version=1 2>/dev/null | jq -r '.packages[] | select(.name=="gtmd") | .version' 2>/dev/null || echo "0.0.0")

.PHONY: all release test check clean man completions

all:
	cargo build --features mpris,youtube

release:
	cargo build --release --features mpris,youtube

test:
	cargo test --features mpris,youtube

check:
	cargo check --features mpris,youtube
	cargo clippy --features mpris,youtube -- -D warnings

clean:
	cargo clean

man:
	./scripts/build/manpages.sh artifacts

completions: release
	./scripts/build/completions.sh "$(CURDIR)/artifacts"
