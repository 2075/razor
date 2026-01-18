.PHONY: build run clean install test

build:
	cargo build --release

run:
	cargo run

clean:
	cargo clean

install:
	cargo install --path .

test:
	cargo test

check:
	cargo check

fmt:
	cargo fmt

lint:
	cargo clippy -- -D warnings
