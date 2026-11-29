.PHONY: test
test:
	cargo fmt --all --check
	cargo clippy --workspace --all-targets -- -D warnings
	cargo test --workspace
	npm --prefix assets/markdown test
	python3 src/clients/apple/tests/ChatReviewTests/run.py macos
	python3 src/clients/apple/tests/ChatReviewTests/run.py simulator
