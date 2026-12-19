CARGO ?= cargo
ARGS ?=

.PHONY: build run test check release clean help

build:
	$(CARGO) build --locked

run:
	@$(CARGO) run --quiet --locked -- $(ARGS)

test:
	$(CARGO) test --locked

check:
	$(CARGO) fmt --check
	$(CARGO) clippy --locked --all-targets -- -D warnings
	$(CARGO) test --locked

release:
	$(CARGO) build --locked --release

clean:
	$(CARGO) clean

help:
	@echo 'make                  Build ./target/debug/pplz'
	@echo 'make run              Open the interactive menu'
	@echo 'make run ARGS="list"  Run a command'
	@echo 'make test             Run tests'
	@echo 'make check            Check formatting, lint and test'
	@echo 'make release          Build ./target/release/pplz'
	@echo 'make clean            Remove build artifacts'
