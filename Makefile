SHELL := /bin/bash
.PHONY: install build test lint format

install:
	uv sync

build:
	maturin develop --release

test:
	cargo test --all-targets --no-fail-fast && pytest

lint:
	cargo clippy --all-targets && ruff check --fix

format:
	cargo fmt && ruff format
