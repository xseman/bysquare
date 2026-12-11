.PHONY: help build test fmt fmt-check lint doc quality clean

.DEFAULT_GOAL := help

## help: Display this help message
help:
	@echo "Available targets:"
	@grep -E '^## ' $(MAKEFILE_LIST) | sed 's/^## /  /'

## build: Build release CLI binary
build:
	@cargo build --release --bin bysquare

## test: Run all unit, integration, and doc tests
test:
	@cargo test --all-targets
	@cargo test --doc

## fmt: Format all Rust source files with rustfmt
fmt:
	@cargo fmt --all

## fmt-check: Check formatting without modifying files
fmt-check:
	@cargo fmt --all -- --check

## lint: Run Clippy with all warnings denied (CI gate)
lint:
	@cargo clippy --all-targets -- -D warnings

## doc: Build crate documentation without warnings
doc:
	@RUSTDOCFLAGS="-D warnings" cargo doc --no-deps

## quality: Run fmt-check, lint, test, and doc
quality: fmt-check lint test doc

## clean: Remove Cargo build artifacts
clean:
	@cargo clean
