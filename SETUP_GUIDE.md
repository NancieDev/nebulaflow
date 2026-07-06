# NebulaFlow Setup & Deployment Guide

## 🚀 Quick Start

### Prerequisites

Ensure you have the following installed:

```bash
# Rust toolchain with WebAssembly support
rustup update
rustup target add wasm32-unknown-unknown

# Soroban CLI (v21.0.0 or later)
cargo install --locked soroban-cli

# Optional: For Makefile support
# On Linux/macOS: comes with the system
# On Windows: install GNU Make or use direct cargo commands
```

### Initial Setup

```bash
# Clone the repository
git clone https://github.com/NancieDev/nebulaflow.git
cd nebulaflow

# Build the project
make build

# Verify tests pass
make test
```

## 📦 Build Process

### Development Build

```bash
make build
```

This creates:
- `target/wasm32-unknown-unknown/release/nebula_flow.wasm` — Raw WebAssembly binary

### Optimized Production Build

```bash
make optimize
```

This creates:
- `target/wasm32-unknown-unknown/release/nebula_flow.optimized.wasm` — Optimized bytecode

**Optimization Benefits:**
- ~30-40% smaller bytecode size
- Lower deployment costs
- Reduced per-call gas overhead
- Dead code elimination

## ✅ Quality Assurance

### Run All Tests

```bash
make test
```

Executes the comprehensive test suite covering:
- Stream lifecycle operations
- Edge cases and boundary conditions
- Authorization enforcement
- Arithmetic precision
- Error scenarios

### Code Quality Checks

```bash
# Format checking
make fmt-check

# Clippy linting
make lint

# Security audit
make audit

# Run all checks
make fmt-check lint audit
```

### Auto-Formatting

```bash
make fmt
```

## 🌐 Testnet Deployment

### Step 1: Generate Account Keys

Create a new Stellar account or use existing keys:

```bash
# Generate a new keypair
soroban keys generate --name testnet_deployer

# Or use an existing secret key
export STELLAR_SECRET_KEY="YOUR_SECRET_KEY_HERE"
```

### Step 2: Fund the Account

1. Visit [Stellar Testnet Faucet](https://laboratory.stellar.org/#account-creator)
2. Enter your public key
3. Confirm the funding

### Step 3: Deploy Contract

```bash
# Build optimized contract
make optimize

# Deploy to testnet
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/nebula_flow.optimized.wasm \
  --source-account testnet_deployer \
  --network testnet
```

The command returns a **contract ID** (hex string). Save this for later use.

### Step 4: Verify Deployment

```bash
# Check contract state
soroban contract info \
  --id YOUR_CONTRACT_ID \
  --network testnet
```

## 🔒 Mainnet Deployment

### Pre-Deployment Checklist

- [ ] Code audit completed and documented
- [ ] All tests pass in release mode
- [ ] Testnet deployment verified
- [ ] No known security issues
- [ ] Sufficient XLM for deployment fees
- [ ] Contract ID saved in secure location

### Deployment Steps

```bash
# Build optimized contract
make optimize

# Deploy to mainnet
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/nebula_flow.optimized.wasm \
  --source-account mainnet_deployer \
  --network public
```

**Important:** This is irreversible. Verify all details before confirming.

### Post-Deployment

- Document the contract ID
- Update configuration files
- Announce deployment to stakeholders
- Monitor for anomalies

## 🎮 Interacting with the Contract

### Setup Client Environment

```bash
# Set environment variables
export CONTRACT_ID="YOUR_CONTRACT_ID"
export NETWORK="testnet"  # or "public"
export SENDER_KEY="YOUR_SENDER_SECRET_KEY"
```

### Example: Create a Stream

```bash
soroban contract invoke \
  --id $CONTRACT_ID \
  --source-account $SENDER_KEY \
  --network $NETWORK \
  -- \
  create_stream \
  --sender SENDER_ADDRESS \
  --recipient RECIPIENT_ADDRESS \
  --token TOKEN_CONTRACT_ID \
  --amount 1000000000 \
  --start_time 1704067200 \
  --end_time 1706745600
```

### Example: Calculate Vested

```bash
soroban contract invoke \
  --id $CONTRACT_ID \
  --network $NETWORK \
  -- \
  calculate_vested \
  --stream_id STREAM_ID
```

## 📊 Monitoring & Debugging

### View Contract Events

```bash
soroban contract events \
  --id $CONTRACT_ID \
  --network $NETWORK \
  --start-ledger 1000000
```

### Query Stream State

```bash
soroban contract read \
  --id $CONTRACT_ID \
  --network $NETWORK \
  --durability persistent
```

### Enable Debug Logging

```bash
export RUST_LOG=debug
make test
```

## 🔧 Troubleshooting

### Build Issues

**Problem:** `target not found wasm32-unknown-unknown`

```bash
# Solution: Add the WebAssembly target
rustup target add wasm32-unknown-unknown
```

**Problem:** `soroban command not found`

```bash
# Solution: Install Soroban CLI
cargo install --locked soroban-cli
```

### Deployment Issues

**Problem:** `Account not funded`

```bash
# Solution: Visit testnet faucet
# https://laboratory.stellar.org/#account-creator
```

**Problem:** `Insufficient fees`

```bash
# Solution: Ensure account has XLM balance
soroban account balance --source-account YOUR_ADDRESS --network testnet
```

### Contract Interaction Issues

**Problem:** `Contract not found`

```bash
# Verify contract ID
soroban contract info --id YOUR_CONTRACT_ID --network testnet
```

**Problem:** `Authorization failed`

```bash
# Ensure source account matches expected caller
# Double-check secret key
```

## 📈 Performance Optimization

### Gas Cost Estimation

**Approximate Gas Costs (Testnet):**

| Operation | Ledger Ops | Est. Cost |
|-----------|-----------|----------|
| create_stream | ~600 | ~3,000 stroops |
| calculate_vested | ~100 | ~500 stroops |
| withdraw | ~300 | ~1,500 stroops |
| cancel | ~400 | ~2,000 stroops |

*Note: Costs vary based on network load and current base fee.*

### Optimization Tips

1. **Batch Operations:** Group multiple streams where possible
2. **Avoid Redundant Calculations:** Cache vesting amounts when possible
3. **TTL Management:** Allow automatic bumping (amortized cost)
4. **Error Validation:** Validate inputs before submission

## 📚 Additional Resources

- [Stellar Soroban Documentation](https://developers.stellar.org/soroban)
- [Soroban SDK Reference](https://docs.rs/soroban-sdk/)
- [Soroban CLI Documentation](https://github.com/stellar/soroban-cli)
- [Stellar Testnet](https://testnet.stellar.expert)
- [Stellar Mainnet](https://stellar.expert/explorer/public)

## 🤝 Support

### Getting Help

- **Documentation:** Review README.md and ARCHITECTURE.md
- **Issues:** Check GitHub Issues for known problems
- **Discussions:** Join community discussions
- **Email:** Contact maintainers for security issues

### Reporting Problems

When reporting issues, include:
- Error message (full stack trace if available)
- Steps to reproduce
- Environment (Rust version, OS, Soroban version)
- Expected behavior vs actual behavior

---

**Happy streaming!** 🌊
