SHELL := /bin/bash
.PHONY: install build test lint format web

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

gui:
	lsof -ti :8787 | xargs kill 2>/dev/null; \
	uv run streamlit run web/main.py --server.port 8787 --server.headless true

