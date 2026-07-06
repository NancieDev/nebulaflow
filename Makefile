.PHONY: build optimize test lint fmt clean help deploy audit

# Build targets
build:
	cargo build --target wasm32-unknown-unknown --release

optimize: build
	soroban contract optimize --wasm target/wasm32-unknown-unknown/release/nebula_flow.wasm --output-dir target/wasm32-unknown-unknown/release

test:
	cargo test --all-features -- --nocapture

test-release:
	cargo test --release --all-features -- --nocapture

# Code quality
lint:
	cargo clippy --all-targets --all-features -- -D warnings

fmt-check:
	cargo fmt -- --check

fmt:
	cargo fmt --all

# Security audit
audit:
	cargo audit

# Deployment
deploy-testnet: optimize
	@echo "Deploying to Stellar testnet..."
	@echo "Run: soroban contract deploy --wasm target/wasm32-unknown-unknown/release/nebula_flow.optimized.wasm --source YOUR_SECRET_KEY --network testnet"

deploy-mainnet: optimize
	@echo "Deploying to Stellar mainnet..."
	@echo "Run: soroban contract deploy --wasm target/wasm32-unknown-unknown/release/nebula_flow.optimized.wasm --source YOUR_SECRET_KEY --network public"

# Cleanup
clean:
	cargo clean
	rm -rf target/

help:
	@echo "NebulaFlow Contract Build System"
	@echo ""
	@echo "Available targets:"
	@echo "  build           - Build contract to WebAssembly"
	@echo "  optimize        - Build and optimize contract bytecode"
	@echo "  test            - Run all tests"
	@echo "  test-release    - Run tests in release mode"
	@echo "  lint            - Run Clippy linter"
	@echo "  fmt-check       - Check code formatting"
	@echo "  fmt             - Auto-format code"
	@echo "  audit           - Run security audit"
	@echo "  deploy-testnet  - Display testnet deployment command"
	@echo "  deploy-mainnet  - Display mainnet deployment command"
	@echo "  clean           - Remove build artifacts"
	@echo "  help            - Show this help message"
