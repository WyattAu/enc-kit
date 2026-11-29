# enc-kit verbs (OMNI-CORE invariant 2). All crates, one target dir.

CARGO ?= cargo

.PHONY: build test lint fmt fmt-check coverage bench ci
build:
	$(CARGO) build --workspace --all-features
test:
	$(CARGO) test --workspace --all-features
lint:
	$(CARGO) clippy --workspace --all-targets -- -D warnings
fmt:
	$(CARGO) fmt --all
fmt-check:
	$(CARGO) fmt --all -- --check
coverage:
	$(CARGO) llvm-cov --workspace --all-features --fail-under-lines 90
bench:
	$(CARGO) bench --workspace --benches
ci: fmt-check lint test
