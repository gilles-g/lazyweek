SHELL := /bin/bash
.SHELLFLAGS := -eu -o pipefail -c
.DEFAULT_GOAL := help

CARGO := cargo
TARGET ?= x86_64-unknown-linux-musl

.PHONY: help run test test-filter snapshots lint fmt build package install smoke demo demo-record clean

help: ## Show this help
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) \
		| awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-12s\033[0m %s\n", $$1, $$2}'

run: ## Run lazyweek: ARGS="--weeks 26"
	$(CARGO) run -- $(ARGS)

test: ## Run every test
	INSTA_UPDATE=no $(CARGO) test

test-filter: ## Run the tests matching FILTER=…
	INSTA_UPDATE=no $(CARGO) test $(FILTER)

snapshots: ## Accept the new screen snapshots, to review in the diff
	INSTA_UPDATE=always $(CARGO) test

lint: ## Check the formatting and run clippy
	$(CARGO) fmt --check
	$(CARGO) clippy --all-targets -- -D warnings

fmt: ## Format the code
	$(CARGO) fmt

build: ## Build the optimized binary
	$(CARGO) build --release

package: ## Archive a release binary in target/dist: TARGET=aarch64-apple-darwin
	$(CARGO) build --release --locked --target $(TARGET)
	mkdir -p target/dist
	tar -czf target/dist/lazyweek-$(TARGET).tar.gz -C target/$(TARGET)/release lazyweek

install: ## Install lazyweek in ~/.cargo/bin
	$(CARGO) install --path . --locked

smoke: ## Drive the binary in tmux on a throwaway workspace
	$(CARGO) build -q
	bash scripts/smoke.sh

demo: ## Try lazyweek on a made-up workspace: ARGS="--weeks 26"
	demo/bin/make-workspace demo/var
	LAZYWEEK_CONFIG=demo/var/config.toml $(CARGO) run -q -- $(ARGS)

demo-record: build ## Record the GIF of the README in doc/images (needs vhs, ttyd and ffmpeg)
	demo/record/record.sh

clean: ## Remove the build artifacts
	$(CARGO) clean
